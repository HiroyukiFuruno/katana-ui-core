#[path = "command_chrome_artifact.rs"]
mod command_chrome_artifact;

#[path = "command_chrome_dropdown.rs"]
mod command_chrome_dropdown;

#[path = "command_chrome_dropdown_render.rs"]
mod command_chrome_dropdown_render;

#[path = "command_chrome_floating.rs"]
mod command_chrome_floating;

#[path = "command_chrome_floating_interaction.rs"]
mod command_chrome_floating_interaction;

#[path = "command_chrome_floating_paint.rs"]
mod command_chrome_floating_paint;

#[path = "command_chrome_interaction.rs"]
mod command_chrome_interaction;

#[path = "command_chrome_paint.rs"]
mod command_chrome_paint;

#[path = "command_chrome_presentation.rs"]
mod command_chrome_presentation;

#[path = "command_chrome_search.rs"]
mod command_chrome_search;

#[path = "command_chrome_search_controls.rs"]
mod command_chrome_search_controls;

#[path = "command_chrome_search_interaction.rs"]
mod command_chrome_search_interaction;

#[path = "command_chrome_search_paint.rs"]
mod command_chrome_search_paint;

#[path = "command_chrome_search_state.rs"]
mod command_chrome_search_state;

#[path = "command_chrome_types.rs"]
mod command_chrome_types;

#[path = "command_chrome/toolbar.rs"]
mod toolbar;

use crate::interaction::placement::Size;

use crate::molecule::command_chrome::CommandChromeToolbar;

use crate::render_model::UiRect;

use crate::svg_raster::{UiSvgRasterConfig, UiSvgRasterizer};

use crate::text_raster::{
    PlatformTextRasterConfig, PlatformTextRasterResources, PlatformTextRasterizer,
};

use command_chrome_paint::paint_command_chrome;

use command_chrome_presentation::toolbar_size;

use std::cell::RefCell;

use std::rc::Rc;

#[cfg(test)]
use std::sync::Arc;

pub use command_chrome_artifact::{
    CommandChromeArtifactFrame, CommandChromePaintOperation, CommandChromePaintOperationKind,
    CommandChromePaintPlan, CommandChromePaintTexture, EguiCommandChromeFloatingArtifactFrame,
    EguiCommandChromeSearchArtifactFrame,
};

pub use command_chrome_types::{
    CommandChromePaintStyle, CommandChromeRasterStyle, EguiCommandChromeActionFrame,
    EguiCommandChromeAdapter, EguiCommandChromeDrawLayer, EguiCommandChromeDropdownFrame,
    EguiCommandChromeDropdownItemFrame, EguiCommandChromeError,
    EguiCommandChromeFloatingFrameRecord, EguiCommandChromeFloatingOutput,
    EguiCommandChromeFrameRecord, EguiCommandChromeOutput, EguiCommandChromeSearchControlFrame,
    EguiCommandChromeSearchFrameRecord, EguiCommandChromeSearchOutput,
    EguiCommandChromeSearchStyle,
};

fn dropdown_focus_return_target(
    events: &[crate::molecule::command_chrome::CommandChromeToolbarEvent],
) -> Option<&str> {
    events.iter().rev().find_map(|event| {
        let crate::molecule::command_chrome::CommandChromeToolbarEvent::DropdownClosed {
            action_id,
            reason,
        } = event
        else {
            return None;
        };
        matches!(
            reason,
            crate::molecule::command_chrome::CommandChromeDropdownCloseReason::Escape
                | crate::molecule::command_chrome::CommandChromeDropdownCloseReason::OutsideClick
                | crate::molecule::command_chrome::CommandChromeDropdownCloseReason::ItemActivated
        )
        .then_some(action_id.as_str())
    })
}

pub(super) fn ui_rect(rect: egui::Rect) -> UiRect {
    UiRect::new(
        rect.min.x.round() as i32,
        rect.min.y.round() as i32,
        rect.width().round().max(0.0) as u32,
        rect.height().round().max(0.0) as u32,
    )
}

#[cfg(test)]
#[path = "command_chrome_tests.rs"]
mod tests;

#[path = "command_chrome/adapter_chrome_command.rs"]
mod adapter_chrome_command;
