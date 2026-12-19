use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const DISABLED_BORDER: u32 = 0x2d2d30;

const SWATCH_X: usize = 18;

const SWATCH_Y: usize = 38;

const SWATCH_SIZE: usize = 28;

const SWATCH_GAP: usize = 10;

const SWATCH_COUNT: usize = 5;

const SWATCH_RING_OFFSET: usize = 3;

const STATUS_X: usize = 18;

const STATUS_Y: usize = 82;

const STATUS_WIDTH: usize = 96;

const STATUS_HEIGHT: usize = 20;

const STATUS_GAP: usize = 8;

const TEXT_X: usize = 7;

const TEXT_Y: usize = 6;

const SELECTED_INDEX: usize = 2;

const SELECT_PRESET_INDEX: usize = 1;

const DISABLED_PRESET_INDEX: usize = 2;

const THEME_PRESET_INDEX: usize = 3;

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ColorSwatchSnapshot {
    pub(super) rect: common::Rect,
    pub(super) fill: u32,
    pub(super) selected: bool,
    pub(super) ring: u32,
}

fn event_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_event == "none" {
        return "event ready";
    }
    scenario.screen_state.last_event
}

fn state_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.state_label != "idle" {
        return scenario.screen_state.state_label;
    }
    match scenario.preset_index {
        SELECT_PRESET_INDEX => "selected=warn",
        DISABLED_PRESET_INDEX => "disabled=true",
        THEME_PRESET_INDEX => "theme ring",
        _ => "color=accent",
    }
}

#[path = "dedicated_dod_atom_swatch_live/draw.rs"]
mod draw;
pub(super) use draw::draw;
#[cfg(test)]
pub(super) use draw::swatches_for_test;
