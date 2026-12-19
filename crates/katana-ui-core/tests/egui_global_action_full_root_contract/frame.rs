use super::*;

pub(super) fn frame(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> (
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    egui::FullOutput,
) {
    let mut frame = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 480.0),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                frame = Some(root.show(ui).expect("global action root frame"));
            });
        },
    );
    output.textures_delta.clear();
    (frame.expect("global action frame"), output)
}

pub(super) fn frame_with_external_input(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> (
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    egui::FullOutput,
    egui::Rect,
    egui::Id,
) {
    let mut frame = None;
    let mut response = None;
    let mut value = String::new();
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 480.0),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                response = Some(egui::TextEdit::singleline(&mut value).show(ui).response);
                frame = Some(root.show(ui).expect("root frame"));
            });
        },
    );
    output.textures_delta.clear();
    let response = response.expect("external input response");
    (
        frame.expect("root frame"),
        output,
        response.rect,
        response.id,
    )
}

#[test]
fn global_action_default_any_policy_allows_modal_focus() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, false, true, Rc::new(RefCell::new(Vec::new()))))
        .expect("retain global action root");
    let _ = frame(&context, &mut root, Vec::new());
    context.memory_mut(|memory| memory.request_focus(egui::Id::unique("modal-query")));
    let (modal, _) = frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        }],
    );
    let mut forwarder = Forwarder(None);
    root.forward_global_events_once(&modal, &mut forwarder)
        .expect("authorize modal shortcut");
    let mut dispatcher = Dispatcher { seen: Vec::new() };
    forwarder
        .0
        .take()
        .expect("captured modal transport")
        .dispatch_once(&mut dispatcher)
        .expect("dispatch modal shortcut");
    assert_eq!(
        dispatcher.seen,
        vec![KucGlobalActionTarget::from_opaque_bytes(
            b"same-global-target"
        )]
    );
}

pub(super) fn guarded_frame(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    disabled: bool,
    clip: bool,
    cover: bool,
) -> (
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    egui::FullOutput,
) {
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 480.0),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_enabled_ui(!disabled, |ui| {
                    if clip {
                        ui.set_clip_rect(egui::Rect::from_min_size(
                            egui::pos2(400.0, 400.0),
                            egui::vec2(10.0, 10.0),
                        ));
                    }
                    result = Some(root.show(ui).expect("root"));
                });
            });
            if cover {
                egui::Area::new(egui::Id::unique("cover"))
                    .fixed_pos(egui::pos2(0.0, 0.0))
                    .order(egui::Order::Tooltip)
                    .show(ui.ctx(), |ui| {
                        ui.allocate_exact_size(egui::vec2(200.0, 80.0), egui::Sense::click());
                    });
            }
        },
    );
    output.textures_delta.clear();
    (result.expect("root frame"), output)
}
