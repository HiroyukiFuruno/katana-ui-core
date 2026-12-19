use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const TRACK_X: usize = 24;

const TRACK_Y: usize = 54;

const TRACK_WIDTH: usize = 224;

const TRACK_HEIGHT: usize = 6;

const KNOB_SIZE: usize = 16;

const KNOB_Y_OFFSET: usize = 5;

const STEP_Y: usize = 74;

const STEP_WIDTH: usize = 2;

const STEP_HEIGHT: usize = 8;

const BASE_STEP_MARK_COUNT: usize = 4;

const DENSE_STEP_MARK_COUNT: usize = 6;

const STATUS_X: usize = 24;

const STATUS_Y: usize = 96;

const STATUS_WIDTH: usize = 96;

const STATUS_HEIGHT: usize = 20;

const STATUS_GAP: usize = 8;

const STATUS_ROW_COUNT: usize = 3;

const TEXT_X: usize = 7;

const TEXT_Y: usize = 6;

const DRAG_PRESET_INDEX: usize = 1;

const STEP_PRESET_INDEX: usize = 2;

const THEME_PRESET_INDEX: usize = 3;

const BASE_VALUE: usize = 42;

const DRAG_VALUE: usize = 64;

const STEP_VALUE: usize = 25;

const THEME_VALUE: usize = 72;

const MAX_VALUE: usize = 100;

fn value_for(scenario: ScenarioContext<'_>) -> usize {
    if scenario.screen_state.has_settings_override()
        || scenario.screen_state.last_action == "slide_drag"
        || scenario.screen_state.last_action == "slide_keyboard_increment"
    {
        return DRAG_VALUE;
    }
    match scenario.preset_index {
        DRAG_PRESET_INDEX => DRAG_VALUE,
        STEP_PRESET_INDEX => STEP_VALUE,
        THEME_PRESET_INDEX => THEME_VALUE,
        _ => BASE_VALUE,
    }
}

fn knob_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == THEME_PRESET_INDEX {
        return common::TOKEN;
    }
    palette.background
}

fn action_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_action == "none" {
        return "drag ready";
    }
    scenario.screen_state.last_action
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
        DRAG_PRESET_INDEX => "value=64",
        STEP_PRESET_INDEX => "step=25",
        THEME_PRESET_INDEX => "theme knob",
        _ => "value=42",
    }
}

#[path = "dedicated_dod_atom_slide_control/draw_track_status.rs"]
mod draw_track_status;
pub(super) use draw_track_status::slide_control;
