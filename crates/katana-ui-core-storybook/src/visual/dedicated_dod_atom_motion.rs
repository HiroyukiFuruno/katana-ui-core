use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const PHASE_PRESET: usize = 1;

const PAUSED_PRESET: usize = 2;

const THEME_LABEL_PRESET: usize = 3;

const SPEED_PRESET: usize = 4;

const SEGMENT_COUNT_PRESET: usize = 5;

const TONE_PRESET: usize = 6;

const SIZE_PRESET: usize = 7;

const SPINNER_BLOCK_COUNT: usize = 6;

#[cfg(test)]
const SPINNER_LABEL_COUNT: usize = 3;

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SpinnerBlockSnapshot {
    pub(super) rect: Rect,
    pub(super) fill: u32,
}

fn extra_segment_width(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == SEGMENT_COUNT_PRESET {
        return m::PX_16;
    }
    m::PX_0
}

fn extra_segment_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == SEGMENT_COUNT_PRESET {
        return palette.accent;
    }
    palette.panel
}

fn leading_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.has_settings_override()
        || scenario.screen_state.has_widget_action()
        || scenario.preset_index == PHASE_PRESET
        || scenario.preset_index == TONE_PRESET
    {
        return common::SUCCESS;
    }
    if scenario.preset_index == THEME_LABEL_PRESET {
        return common::TOKEN;
    }
    palette.accent
}

fn token_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == PAUSED_PRESET {
        return palette.panel;
    }
    common::TOKEN
}

fn purple_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == THEME_LABEL_PRESET {
        return palette.text;
    }
    common::PURPLE
}

fn warn_color(scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == PAUSED_PRESET || scenario.preset_index == TONE_PRESET {
        return common::SUCCESS;
    }
    common::WARN
}

fn tick_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == PHASE_PRESET || scenario.screen_state.has_widget_action() {
        return "motion tick: 7/12";
    }
    if scenario.preset_index == SPEED_PRESET {
        return "speed=96ms";
    }
    if scenario.preset_index == SEGMENT_COUNT_PRESET {
        return "segments=5";
    }
    "motion tick: 6/12"
}

fn motion_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == PAUSED_PRESET {
        return "reduced motion: on";
    }
    if scenario.preset_index == TONE_PRESET {
        return "tone=accent";
    }
    if scenario.preset_index == SIZE_PRESET {
        return "size=large";
    }
    "reduced motion: paused"
}

fn label_text(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == THEME_LABEL_PRESET {
        return "label: Theme token";
    }
    "label: Saving"
}

#[path = "dedicated_dod_atom_motion/spinner_blocks_container.rs"]
mod spinner_blocks_container;
pub(super) use spinner_blocks_container::spinner;
#[cfg(test)]
pub(super) use spinner_blocks_container::{spinner_blocks_for_test, spinner_labels_for_test};
