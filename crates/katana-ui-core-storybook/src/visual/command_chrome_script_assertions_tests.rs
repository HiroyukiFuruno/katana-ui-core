use super::super::command_chrome_script::CommandChromeScriptFrame;

use katana_ui_core::atom::TextAreaEvent;

use katana_ui_core::molecule::command_chrome::{
    CommandChromeDropdownCloseReason, CommandChromeSearchEvent, CommandChromeToolbarEvent,
    FloatingCommandToolbarCloseReason, FloatingCommandToolbarEvent,
};

use katana_ui_core::molecule::structured::SearchControlStripEvent;

use katana_ui_core::text_surface::TextSurfaceEvent;

use std::io;

pub(super) const FRAME_COUNT: usize = 34;

const TOOLBAR_ACTION_COUNT: usize = 13;

const FLOATING_ACTION_COUNT: usize = 3;

const SEARCH_CONTROL_COUNT: usize = 9;

const DROPDOWN_ITEM_COUNT: usize = 17;

const FLOATING_RETURN_TARGET: &str = "storybook-return-target";

pub(super) fn assert_initial_floating_surface(frame: &CommandChromeScriptFrame) -> io::Result<()> {
    let record = frame
        .floating
        .record
        .as_ref()
        .ok_or_else(|| io::Error::other("initial fixture must show the floating toolbar"))?;
    assert_eq!(FLOATING_ACTION_COUNT, record.toolbar.actions.len());
    assert!(record.tooltip_bounds.is_none());
    Ok(())
}

pub(super) fn assert_dropdown_item_activated(frame: &CommandChromeScriptFrame, item_id: &str) {
    assert!(frame.toolbar.events.iter().any(|event| {
        matches!(
            event,
            CommandChromeToolbarEvent::DropdownItemActivated {
                action_id,
                item_id: actual,
            } if action_id.as_str() == "code-block" && actual.as_str() == item_id
        )
    }));
}

pub(super) fn artifact_hashes(
    frame: &CommandChromeScriptFrame,
) -> (String, String, Option<(String, String)>, String, String) {
    let floating = frame.floating.artifact.as_ref().map(|artifact| {
        (
            artifact.frame_record_hash.clone(),
            artifact.paint_plan_hash.clone(),
        )
    });
    (
        frame.toolbar.artifact.frame_record_hash.clone(),
        frame.toolbar.artifact.paint_plan_hash.clone(),
        floating,
        frame.search.artifact.frame_record_hash.clone(),
        frame.search.artifact.paint_plan_hash.clone(),
    )
}

#[path = "command_chrome_script_assertions_tests/assert_command_dropdown.rs"]
mod assert_command_dropdown;
pub(super) use assert_command_dropdown::{
    assert_dropdown_closed, assert_dropdown_focus, assert_dropdown_opened,
    assert_fixture_inventory, assert_floating_closed, assert_floating_command,
    assert_floating_event, assert_hover_tooltip, assert_no_command, assert_no_toolbar_command,
    assert_search_event, assert_text_event, assert_toolbar_command,
};
