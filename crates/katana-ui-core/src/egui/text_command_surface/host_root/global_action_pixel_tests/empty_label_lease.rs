use super::*;

pub(super) fn lease(revision: u64) -> EguiTextCommandSurfaceHostProjectionLease {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("global-pixel").value("本文⭐️"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, WIDTH, HEIGHT),
    ));
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"global-pixel-host",
        EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("global-pixel")),
            text: TextSurfacePresentation::from_props(surface.props()),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let action = KucGlobalAction::new(
        KucGlobalActionTarget::from_opaque_bytes(b"global-pixel-target"),
        "Pixel action",
        KucGlobalShortcut::new(
            egui::Key::F,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        ),
    );
    EguiTextCommandSurfaceHostProjectionLease::new(token, |_| Ok(None))
        .with_global_actions(KucGlobalActionsProjection::new("Global actions").action(action))
}

pub(super) fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    scale: f32,
) -> Pixels {
    context.enable_accesskit();
    context.set_pixels_per_point(scale);
    let mut frame = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(WIDTH as f32, HEIGHT as f32),
            )),
            events,
            ..Default::default()
        },
        |ui| frame = Some(root.show(ui).expect("frame")),
    );
    output.textures_delta.clear();
    let nodes = &output
        .platform_output
        .accesskit_update
        .expect("AccessKit output")
        .nodes;
    let bounds = |label: &str| {
        nodes
            .iter()
            .find(|(_, node)| node.label() == Some(label))
            .and_then(|(_, node)| {
                node.bounds().map(|rect| {
                    egui::Rect::from_min_max(
                        egui::pos2(rect.x0 as f32, rect.y0 as f32),
                        egui::pos2(rect.x1 as f32, rect.y1 as f32),
                    )
                })
            })
    };
    let frame = frame.expect("host frame");
    Pixels {
        rgba: frame.output.rgba_pixels().to_vec(),
        canvas: frame.output.evidence_composite.canvas.ui_rect(),
        trigger: bounds("Global actions").expect("trigger bounds"),
        action: bounds("Pixel action"),
    }
}

pub(super) fn pixel(frame: &Pixels, x: i32, y: i32) -> [u8; RGBA_CHANNELS] {
    let offset = ((y - frame.canvas.y) as usize * frame.canvas.width as usize
        + (x - frame.canvas.x) as usize)
        * RGBA_CHANNELS;
    frame.rgba[offset..offset + RGBA_CHANNELS]
        .try_into()
        .expect("pixel")
}

pub(super) fn crop(frame: &Pixels, rect: egui::Rect) -> Vec<[u8; RGBA_CHANNELS]> {
    (rect.min.y as i32..rect.max.y as i32)
        .flat_map(|y| (rect.min.x as i32..rect.max.x as i32).map(move |x| pixel(frame, x, y)))
        .collect()
}

pub(super) fn empty_label_lease(
    routed: std::rc::Rc<std::cell::Cell<usize>>,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("global-pixel").value("body"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, WIDTH, HEIGHT),
    ));
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"global-pixel-host",
        EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("global-pixel")),
            text: TextSurfacePresentation::from_props(surface.props()),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let observed = std::rc::Rc::clone(&routed);
    let action = KucGlobalAction::new(
        KucGlobalActionTarget::from_opaque_bytes(b"target"),
        "Action",
        KucGlobalShortcut::new(
            egui::Key::F,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        ),
    );
    EguiTextCommandSurfaceHostProjectionLease::new(token, move |_| {
        observed.set(observed.get() + 1);
        Ok(None)
    })
    .with_global_actions(KucGlobalActionsProjection::new("").action(action))
}

pub(super) fn empty_label_is_rejected(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
) -> bool {
    let mut result = None;
    let mut output = context.run_ui(global_shortcut_input(), |ui| result = Some(root.show(ui)));
    output.textures_delta.clear();
    matches!(result, Some(Err(super::super::EguiTextCommandSurfaceRootFactoryError::Root(message))) if message.contains("platform text raster request must not be empty"))
}

#[test]
fn empty_global_menu_label_returns_error_without_host_effect() {
    use std::cell::Cell;
    use std::rc::Rc;
    let routed = Rc::new(Cell::new(0));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(empty_label_lease(Rc::clone(&routed)))
        .expect("root");
    let context = egui::Context::default();
    assert!(empty_label_is_rejected(&mut root, &context));
    assert_eq!(routed.get(), 0);
    assert!(root.process.root.global_renderer.is_some());
}
