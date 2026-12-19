use super::*;

impl NavigationActionPort for Port {
    fn activate(&mut self, _: NavigationTarget) -> Result<(), NavigationPortError> {
        Ok(())
    }
}

pub(super) fn root() -> EguiTextCommandSurfaceHostRoot {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("host-root-unit").value("opaque text"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    ));
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: None,
        text: TextSurfacePresentation::from_props(text.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    let operations = vec![
        PreviewOperation::new("run", "Run", "run preview action")
            .action(NavigationTarget::new("preview-action")),
        PreviewOperation::new("hidden", "hidden", "hidden control")
            .enabled(false)
            .action(NavigationTarget::new("never")),
        PreviewOperation::new("outline", "Outline", "show outline")
            .icon("+")
            .outline(vec![
                NavigationEntry::new("parent", "parent", "outline parent").child(
                    NavigationEntry::new("leaf", "leaf", "outline leaf")
                        .target(NavigationTarget::new("opaque-leaf")),
                ),
            ]),
        PreviewOperation::new("empty", "Empty", "show empty outline"),
    ];
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"preview-controls",
        presentation,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        |_context: KucRootEventBatchContext| Ok::<_, KucOpaqueHostEffectError>(None),
    )
    .with_editor_viewport(
        EditorViewportProjectionLease::new(
            UiImageSurfaceProps::new("preview", 1, 1, vec![255; 4]).expect("image"),
        )
        .with_controls(
            PreviewControlsProjectionLease::new(operations, Port)
                .hover_delay_ms(300)
                .current_target(NavigationTarget::new("opaque-leaf")),
        ),
    );
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .expect("retained root")
}

pub(super) fn context() -> egui::Context {
    let context = egui::Context::default();
    context.global_style_mut(|style| style.animation_time = 0.0);
    context.options_mut(|options| options.sync_window_theme = false);
    context
}

pub(super) fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    enabled: bool,
    time: f64,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    context.enable_accesskit();
    let mut record = None;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
            time: Some(time),
            events,
            ..Default::default()
        },
        |ui| {
            let mut show = |ui: &mut egui::Ui| {
                record = Some(root.show(ui).expect("root frame"));
            };
            if enabled {
                show(ui);
            } else {
                ui.add_enabled_ui(false, show);
            }
        },
    );
    full.textures_delta.clear();
    record.expect("frame");
    full
}

pub(super) fn repaint_delay(output: &egui::FullOutput) -> Duration {
    output.viewport_output[&egui::ViewportId::ROOT].repaint_delay
}

#[test]
fn stationary_hover_reserves_only_the_remaining_delay_then_opens_at_the_deadline() {
    let context = context();
    let mut root = root();
    let _ = frame(&context, &mut root, true, 0.0, Vec::new());
    let settled = frame(&context, &mut root, true, 0.0, Vec::new());
    assert_eq!(repaint_delay(&settled), Duration::MAX);
    let point = bounds(&settled, "show outline").center();

    let started = frame(&context, &mut root, true, 1.0, pointer(point));
    assert!(!has_label(&started, "outline parent"));
    assert_eq!(
        context.input(|input| input.pointer.hover_pos()),
        Some(point)
    );
    assert!(bounds(&started, "show outline").contains(point));
    assert_eq!(repaint_delay(&started), Duration::ZERO);

    let pointer_refresh = frame(&context, &mut root, true, 1.0, Vec::new());
    assert!(!has_label(&pointer_refresh, "outline parent"));
    assert_eq!(
        context.input(|input| input.pointer.hover_pos()),
        Some(point)
    );
    assert!(bounds(&pointer_refresh, "show outline").contains(point));
    assert_eq!(repaint_delay(&pointer_refresh), Duration::ZERO);

    let pending = frame(&context, &mut root, true, 1.0, Vec::new());
    assert!(!has_label(&pending, "outline parent"));
    assert_eq!(repaint_delay(&pending), scheduled_delay(HOVER_DELAY));

    let still_pending = frame(&context, &mut root, true, 1.125, Vec::new());
    assert!(!has_label(&still_pending, "outline parent"));
    assert_eq!(
        repaint_delay(&still_pending),
        scheduled_delay(Duration::from_millis(175))
    );

    let later_pending = frame(&context, &mut root, true, 1.1875, Vec::new());
    assert!(!has_label(&later_pending, "outline parent"));
    assert_eq!(
        repaint_delay(&later_pending),
        scheduled_delay(Duration::from_millis(113))
    );

    let opened = frame(&context, &mut root, true, 1.3125, Vec::new());
    assert!(has_label(&opened, "outline parent"));
}
