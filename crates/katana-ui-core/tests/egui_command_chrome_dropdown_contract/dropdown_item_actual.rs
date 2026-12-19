use super::*;

#[test]
fn actual_egui_dropdown_icon_raster_failure_propagates_from_item_rendering() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut toolbar = CommandChromeToolbar::new()
        .display_mode(CommandChromeDisplayMode::LabelOnly)
        .action(
            CommandChromeAction::new("invalid-icon", "Invalid icon").dropdown(
                CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary).item(
                    CommandChromeDropdownItem::new("broken", "Broken").icon(UiIconProps::new("")),
                ),
            ),
        );

    let (_, result) = run_frame(&context, &mut adapter, &mut toolbar, Vec::new());
    let error = result
        .expect("dropdown rendering should produce a result")
        .expect_err("an empty item SVG must fail through the real raster route");
    assert!(matches!(
        error,
        katana_ui_core::egui::command_chrome::EguiCommandChromeError::Svg(_)
    ));
}

#[test]
fn actual_egui_dropdown_keyboard_skips_disabled_item_and_escape_closes_it() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut toolbar = menu_only_toolbar();
    let opened = open_dropdown(&context, &mut adapter, &mut toolbar);
    assert_eq!(Some("plain"), focused_item(&opened));

    let moved = frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![key_event(egui::Key::ArrowDown)],
    );
    assert!(
        moved
            .events
            .contains(&CommandChromeToolbarEvent::DropdownFocusChanged {
                action_id: "code-block".into(),
                item_id: "markdown".into(),
            })
    );
    let focused = frame(&context, &mut adapter, &mut toolbar, Vec::new());
    assert_eq!(Some("markdown"), focused_item(&focused));

    let escaped = frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![key_event(egui::Key::Escape)],
    );
    assert!(
        escaped
            .events
            .contains(&CommandChromeToolbarEvent::DropdownClosed {
                action_id: "code-block".into(),
                reason: CommandChromeDropdownCloseReason::Escape,
            })
    );
    assert!(
        frame(&context, &mut adapter, &mut toolbar, Vec::new())
            .record
            .dropdown
            .is_none()
    );
}

pub(super) fn open_dropdown(
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    toolbar: &mut CommandChromeToolbar,
) -> EguiCommandChromeOutput {
    let initial = frame(context, adapter, toolbar, Vec::new());
    let point = center(initial.record.actions[0].bounds);
    let _ = frame(context, adapter, toolbar, vec![pointer_button(point, true)]);
    frame(
        context,
        adapter,
        toolbar,
        vec![pointer_button(point, false)],
    )
}

pub(super) fn focused_item(output: &EguiCommandChromeOutput) -> Option<&str> {
    output
        .record
        .dropdown
        .as_ref()?
        .items
        .iter()
        .find(|item| item.focused)
        .map(|item| item.item_id.as_str())
}

pub(super) fn raster_style() -> CommandChromeRasterStyle {
    CommandChromeRasterStyle {
        font: FontToken {
            name: "command".to_string(),
            family: FontFamily::Monospace,
            size: 16.0,
            weight: 400,
        },
        text_color_rgba: [235, 235, 235, 255],
        icon_color: RgbaColor::new(235, 235, 235, 255),
        line_height_px: 24.0,
        icon_size_px: 16,
    }
}

pub(super) fn run_frame(
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    toolbar: &mut CommandChromeToolbar,
    events: Vec<egui::Event>,
) -> (
    egui::FullOutput,
    Option<
        Result<
            EguiCommandChromeOutput,
            katana_ui_core::egui::command_chrome::EguiCommandChromeError,
        >,
    >,
) {
    let mut output = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            output = Some(adapter.show_toolbar(ui, toolbar, &raster_style(), &paint_style()));
        },
    );
    full_output.textures_delta.clear();
    (full_output, output)
}

pub(super) fn frame(
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    toolbar: &mut CommandChromeToolbar,
    events: Vec<egui::Event>,
) -> EguiCommandChromeOutput {
    expect_output(run_frame(context, adapter, toolbar, events).1)
}
