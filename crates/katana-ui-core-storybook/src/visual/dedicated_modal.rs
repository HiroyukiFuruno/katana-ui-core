use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect};

use super::dedicated_dod_metrics as m;

use super::dedicated_modal_labels;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const BACKDROP_X: usize = m::PX_18;

const BACKDROP_Y: usize = m::PX_32;

const BACKDROP_WIDTH: usize = m::PX_148;

const BACKDROP_HEIGHT: usize = m::PX_68;

pub(super) const DIALOG_X: usize = m::PX_38;

pub(super) const DIALOG_Y: usize = m::PX_42;

const DIALOG_WIDTH: usize = m::PX_108;

const DIALOG_HEIGHT: usize = m::PX_46;

pub(super) const NATIVE_X: usize = m::PX_188;

pub(super) const NATIVE_Y: usize = m::PX_38;

pub(super) const NATIVE_WIDTH: usize = m::PX_118;

const NATIVE_HEIGHT: usize = m::PX_54;

const CLOSE_X: usize = m::PX_58;

const CLOSE_Y: usize = m::PX_66;

const CLOSE_WIDTH: usize = m::PX_58;

const CLOSE_HEIGHT: usize = m::PX_18;

pub(super) const STATUS_X: usize = m::PX_20;

pub(super) const STATUS_Y: usize = m::PX_96;

pub(super) const STATUS_WIDTH: usize = m::PX_96;

pub(super) const STATUS_GAP: usize = m::PX_8;

pub(super) const STATUS_TEXT_X: usize = 7;

pub(super) const STATUS_TEXT_Y: usize = 5;

pub(super) const LABEL_X_OFFSET: usize = m::PX_10;

pub(super) const FIRST_LABEL_Y_OFFSET: usize = m::PX_8;

pub(super) const LABEL_GAP: usize = m::PX_16;

const BLOCK_COUNT: usize = 4;

const ESCAPE_PRESET_INDEX: usize = 1;

pub(super) const FOCUS_PRESET_INDEX: usize = 2;

const PARENT_BLOCK_PRESET_INDEX: usize = 3;

const TITLE_SIZE_PRESET_INDEX: usize = 4;

#[cfg(test)]
const MODAL_BLOCK_COUNT: usize = BLOCK_COUNT;

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ModalBlockSnapshot {
    pub(super) rect: Rect,
    pub(super) fill: u32,
}

pub(super) fn dialog_text(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.has_widget_action() || scenario.screen_state.has_settings_override() {
        return palette.background;
    }
    palette.text
}

pub(super) fn native_text(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == FOCUS_PRESET_INDEX {
        return palette.background;
    }
    palette.muted
}

pub(super) fn dialog_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == ESCAPE_PRESET_INDEX {
        return "Esc close";
    }
    "Overlay dialog"
}

pub(super) fn native_body_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == FOCUS_PRESET_INDEX {
        return "focus returns";
    }
    "focus trap / Esc"
}

pub(super) fn action_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_action == "none" {
        return "action ready";
    }
    scenario.screen_state.last_action
}

pub(super) fn state_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.state_label == "idle" {
        return "open=true";
    }
    scenario.screen_state.state_label
}

#[path = "dedicated_modal/modal_fill_blocks.rs"]
mod modal_fill_blocks;
pub(super) use modal_fill_blocks::modal;
#[cfg(test)]
pub(super) use modal_fill_blocks::modal_blocks_for_test;
