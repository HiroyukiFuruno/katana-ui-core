use super::*;

#[test]
fn invalid_action_icon_fails_closed() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut toolbar = CommandChromeToolbar::new().action(
        CommandChromeAction::new("invalid", "Invalid").icon(UiIconProps::new("not-an-svg")),
    );
    let mut output = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut toolbar,
        Vec::new(),
        &mut output,
    );
    assert!(output.is_some_and(|result| result.is_err()));
}

#[test]
fn invalid_dropdown_item_icon_fails_closed_during_layout() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let dropdown = CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary).item(
        CommandChromeDropdownItem::new("invalid", "Invalid").icon(UiIconProps::new("not-an-svg")),
    );
    let mut toolbar = CommandChromeToolbar::new()
        .action(CommandChromeAction::new("menu", "Menu").dropdown(dropdown));
    let mut output = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut toolbar,
        Vec::new(),
        &mut output,
    );
    assert!(output.is_some_and(|result| result.is_err()));
}

#[test]
fn invalid_open_dropdown_item_fails_closed_during_presentation() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let dropdown = CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary)
        .item(CommandChromeDropdownItem::new("invalid", "Invalid"));
    let mut toolbar = CommandChromeToolbar::new()
        .action(CommandChromeAction::new("menu", "Menu").dropdown(dropdown));
    let _ = toolbar.apply_action(CommandChromeToolbarAction::update_dropdown_layout(
        "menu",
        katana_ui_core::molecule::command_chrome::CommandChromeDropdownLayout::new(
            Rect::new(0, 0, 20, 20),
            Rect::new(0, 0, 200, 100),
            Size::new(80, 30),
        ),
    ));
    let _ = toolbar.apply_action(CommandChromeToolbarAction::activate("menu"));
    let mut value = serde_json::to_value(&toolbar).expect("toolbar serialization");
    value["actions"][0]["dropdown"]["items"][0]["icon"] =
        serde_json::to_value(UiIconProps::new("not-an-svg")).expect("invalid icon serialization");
    let mut toolbar: CommandChromeToolbar =
        serde_json::from_value(value).expect("open invalid dropdown fixture");
    let mut output = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut toolbar,
        Vec::new(),
        &mut output,
    );
    assert!(output.is_some_and(|result| result.is_err()));
}

#[test]
fn actual_egui_toolbar_rejects_disabled_command_clicks() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut toolbar = toolbar(true);
    let mut output = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut toolbar,
        Vec::new(),
        &mut output,
    );
    let Some(output) = output else {
        return;
    };
    let Ok(output) = output else {
        return;
    };
    let bounds = output.record.actions[0].bounds;
    let point = egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    );
    let mut press = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(point, true)],
        &mut press,
    );
    let mut release = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(point, false)],
        &mut release,
    );
    let Some(release) = release else {
        return;
    };
    assert!(release.is_ok());
    let Ok(release) = release else {
        return;
    };
    assert!(release.events.is_empty());
}

pub(super) fn toolbar(disabled: bool) -> CommandChromeToolbar {
    CommandChromeToolbar::new()
        .display_mode(CommandChromeDisplayMode::IconLeading)
        .action(
            CommandChromeAction::new("bold", "太字 ⭐️")
                .icon(icon())
                .tooltip("太字 ⭐️")
                .disabled(disabled),
        )
}

pub(super) fn icon() -> UiIconProps {
    CommandChromeIcon::EmphasisStrong.icon_props()
}

pub(super) fn raster_style() -> CommandChromeRasterStyle {
    CommandChromeRasterStyle {
        font: FontToken {
            name: "command".to_string(),
            family: FontFamily::Monospace,
            size: FONT_SIZE,
            weight: FONT_WEIGHT,
        },
        text_color_rgba: [235, 235, 235, 255],
        icon_color: RgbaColor::new(235, 235, 235, 255),
        line_height_px: LINE_HEIGHT,
        icon_size_px: 16,
    }
}
