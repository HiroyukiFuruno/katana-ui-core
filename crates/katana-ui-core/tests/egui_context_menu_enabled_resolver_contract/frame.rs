use super::*;

pub(super) fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> Result<
    (
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
        egui::FullOutput,
    ),
    EguiTextCommandSurfaceRootFactoryError,
> {
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 360.0),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                result = Some(root.show(ui));
            });
        },
    );
    output.textures_delta.clear();
    result
        .expect("host root frame")
        .map(|value| (value, output))
}

pub(super) fn frame_with_texture_limit(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    max_texture_side: usize,
) -> Result<
    (
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
        egui::FullOutput,
    ),
    EguiTextCommandSurfaceRootFactoryError,
> {
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            max_texture_side: Some(max_texture_side),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 360.0),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                result = Some(root.show(ui));
            });
        },
    );
    match result.expect("host root frame") {
        Ok(value) => Ok((value, output)),
        Err(error) => {
            output.textures_delta.clear();
            Err(error)
        }
    }
}

pub(super) fn frame_with_parent_enabled(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    enabled: bool,
) -> Result<
    (
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
        egui::FullOutput,
    ),
    EguiTextCommandSurfaceRootFactoryError,
> {
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 360.0),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    result = Some(root.show(ui));
                });
            });
        },
    );
    output.textures_delta.clear();
    result
        .expect("host root frame")
        .map(|value| (value, output))
}

#[test]
fn child_item_resolution_failure_rejects_the_entire_visible_frame() {
    let context = egui::Context::default();
    let router_events = Rc::new(RefCell::new(0));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(
            1,
            |id, enabled| {
                if id == "context.child" {
                    Err(KucContextMenuEnabledResolverError)
                } else {
                    Ok(enabled)
                }
            },
            Rc::clone(&router_events),
        ))
        .expect("root");
    let (closed, _) = frame(&context, &mut root, Vec::new()).expect("closed frame");
    let mut request = closed
        .interaction_locator()
        .request_context_open()
        .expect("open request");
    let mut input = egui::RawInput::default();
    request
        .apply_to_raw_input_once(&mut input)
        .expect("open input");
    let error = frame(&context, &mut root, input.events)
        .err()
        .expect("child resolver must reject frame");
    assert!(matches!(
        error,
        EguiTextCommandSurfaceRootFactoryError::ContextMenuEnabledResolver(_)
    ));
    assert_eq!(*router_events.borrow(), 0);
}
