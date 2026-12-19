use super::super::command_chrome_fixture::{FRAME_HEIGHT, FRAME_WIDTH};

use super::super::command_chrome_surface::show_command_chrome;

use super::{CommandChromeScriptError, CommandChromeScriptFrame};

use katana_ui_core::egui::command_chrome::EguiCommandChromeAdapter;

use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchStrip, CommandChromeToolbar, FloatingCommandToolbar,
};

use katana_ui_core::render_model::UiRect;

const CENTER_DIVISOR: f32 = 2.0;

pub(super) fn floating_action(
    frames: &[CommandChromeScriptFrame],
) -> Result<UiRect, CommandChromeScriptError> {
    last(frames)?
        .floating
        .record
        .as_ref()
        .and_then(|record| {
            record
                .toolbar
                .actions
                .iter()
                .find(|action| action.action_id == "floating-bold")
        })
        .map(|action| action.bounds)
        .ok_or_else(|| {
            CommandChromeScriptError::message(
                "visible floating toolbar did not expose action bounds",
            )
        })
}

pub(super) fn search_control(
    frames: &[CommandChromeScriptFrame],
    suffix: &str,
) -> Result<UiRect, CommandChromeScriptError> {
    last(frames)?
        .search
        .record
        .controls
        .iter()
        .find(|control| control.control_id.ends_with(suffix))
        .map(|control| control.bounds)
        .ok_or_else(|| {
            CommandChromeScriptError::message(format!(
                "search control `{suffix}` did not expose bounds"
            ))
        })
}

pub(super) fn outside_target(
    frames: &[CommandChromeScriptFrame],
) -> Result<egui::Pos2, CommandChromeScriptError> {
    Ok(center(query_bounds(frames)?))
}

pub(super) fn center(bounds: UiRect) -> egui::Pos2 {
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / CENTER_DIVISOR,
        bounds.y as f32 + bounds.height as f32 / CENTER_DIVISOR,
    )
}

pub(super) fn key_event(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

#[cfg(test)]
#[path = "command_chrome_script_frame/error_tests.rs"]
mod error_tests;

#[cfg(test)]
#[path = "command_chrome_script_frame/tests.rs"]
mod tests;

#[path = "command_chrome_script_frame/push_events_toolbar.rs"]
mod push_events_toolbar;
use push_events_toolbar::last;
pub(super) use push_events_toolbar::{
    click_events, push_events, query_bounds, replace_bounds, run_frame, toolbar_action,
    toolbar_secondary,
};
