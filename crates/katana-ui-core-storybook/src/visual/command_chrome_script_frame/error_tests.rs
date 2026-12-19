use super::*;
use crate::visual::command_chrome_fixture::{floating_fixture, search_fixture};
#[cfg(test)]
use crate::visual::command_chrome_script::command_chrome_script_frame::push_events_toolbar::push;
use katana_ui_core::molecule::command_chrome::CommandChromeAction;
use katana_ui_core::render_model::UiIconProps;

#[test]
fn invalid_svg_failure_propagates_through_frame_push() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut toolbar = CommandChromeToolbar::new().action(
        CommandChromeAction::new("invalid", "Invalid").icon(UiIconProps::new("not valid svg")),
    );
    let mut floating = floating_fixture();
    let mut search = search_fixture(false);
    let mut frames = Vec::new();
    assert!(
        push(
            &mut frames,
            &context,
            &mut adapter,
            &mut toolbar,
            &mut floating,
            &mut search,
            Vec::new(),
        )
        .is_err()
    );
    assert!(frames.is_empty());
}
