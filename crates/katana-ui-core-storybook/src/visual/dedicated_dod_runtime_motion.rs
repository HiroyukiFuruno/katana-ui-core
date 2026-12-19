use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const REDUCED_PRESET: usize = 1;

const FORCE_IGNORE_PRESET: usize = 2;

const PER_MOLECULE_PRESET: usize = 3;

const BLOCK_COUNT: usize = 5;

const LABEL_COUNT: usize = 3;

fn scale_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario
        .screen_state
        .live
        .runtime_structured
        .motion
        .keyboard_phase
        > 0
    {
        return common::PURPLE;
    }
    if scenario.preset_index == REDUCED_PRESET {
        return palette.panel;
    }
    palette.surface
}

fn policy_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == FORCE_IGNORE_PRESET {
        return "policy=ignore";
    }
    "policy=respect"
}

fn state_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == REDUCED_PRESET {
        return "instant=true";
    }
    if scenario.screen_state.has_widget_action() {
        return "phase=tick";
    }
    "duration=200 distance=8"
}

#[path = "dedicated_dod_runtime_motion/width_slide_shimmer.rs"]
mod width_slide_shimmer;
pub(super) use width_slide_shimmer::motion;
