use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect};

use super::dedicated_dod_metrics as m;

use super::dedicated_dod_molecule_split_pane_labels as split_pane_labels;

use super::dedicated_dod_molecule_split_pane_labels::{
    ALIGN_PRESET_INDEX, AXIS_PRESET_INDEX, DEFAULT_RATIO_PERCENT, GAP_PRESET_INDEX,
    HANDLE_PRESET_INDEX, KEYBOARD_PRESET_INDEX, MAX_PRESET_INDEX, MIN_PRESET_INDEX,
    OVERFLOW_PRESET_INDEX, RATIO_PRESET_INDEX, RESET_PRESET_INDEX,
};

use super::layout_metrics::LayoutRect;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const PANEL_X: usize = m::PX_18;

const PANEL_Y: usize = m::PX_36;

const PANEL_WIDTH: usize = m::PX_252;

const PANEL_HEIGHT: usize = m::PX_56;

const LEFT_WIDTH: usize = m::PX_92;

const RESET_LEFT_WIDTH: usize = m::PX_116;

const CLAMP_LEFT_WIDTH: usize = m::PX_72;

const KEYBOARD_LEFT_WIDTH: usize = m::PX_128;

const HANDLE_HEIGHT: usize = m::PX_56;

const VERTICAL_HANDLE_Y: usize = m::PX_62;

const SPLIT_BLOCK_COUNT: usize = 6;

fn left_width_for(scenario: ScenarioContext<'_>) -> usize {
    if scenario.screen_state.live.split_pane.dragging()
        || scenario.screen_state.live.split_pane.resized()
        || scenario.screen_state.live.split_pane.ratio_percent() != DEFAULT_RATIO_PERCENT
    {
        return PANEL_WIDTH * usize::from(scenario.screen_state.live.split_pane.ratio_percent())
            / 100;
    }
    if scenario.preset_index == GAP_PRESET_INDEX {
        return m::PX_84;
    }
    if scenario.preset_index == ALIGN_PRESET_INDEX {
        return m::PX_104;
    }
    if scenario.preset_index == OVERFLOW_PRESET_INDEX {
        return m::PX_78;
    }
    if scenario.preset_index == RATIO_PRESET_INDEX {
        return m::PX_142;
    }
    if scenario.preset_index == MIN_PRESET_INDEX {
        return CLAMP_LEFT_WIDTH;
    }
    if scenario.preset_index == MAX_PRESET_INDEX {
        return m::PX_160;
    }
    if scenario.preset_index == KEYBOARD_PRESET_INDEX {
        return KEYBOARD_LEFT_WIDTH;
    }
    if scenario.preset_index == RESET_PRESET_INDEX || scenario.screen_state.has_widget_action() {
        return RESET_LEFT_WIDTH;
    }
    LEFT_WIDTH
}

pub(super) fn resize_handle_rect(origin_x: usize, origin_y: usize) -> LayoutRect {
    LayoutRect::new(
        origin_x + PANEL_X + PANEL_WIDTH - m::PX_12,
        origin_y + PANEL_Y + PANEL_HEIGHT - m::PX_12,
        m::PX_12,
        m::PX_12,
    )
}

fn clamp_marker_width(scenario: ScenarioContext<'_>) -> usize {
    if scenario.screen_state.live.split_pane.resized() {
        return m::PX_20;
    }
    if scenario.preset_index == MIN_PRESET_INDEX {
        return m::PX_22;
    }
    if scenario.preset_index == MAX_PRESET_INDEX {
        return m::PX_18;
    }
    if scenario.preset_index == OVERFLOW_PRESET_INDEX {
        return m::PX_16;
    }
    if scenario.preset_index == KEYBOARD_PRESET_INDEX {
        return m::PX_14;
    }
    m::PX_8
}

#[cfg(test)]
#[path = "dedicated_dod_molecule_split_pane/tests.rs"]
mod tests;

#[path = "dedicated_dod_molecule_split_pane/blocks_split_handle.rs"]
mod blocks_split_handle;
pub(super) use blocks_split_handle::{handle_drag_rect, split_pane};

#[cfg(test)]
use blocks_split_handle::handle_width_for;
