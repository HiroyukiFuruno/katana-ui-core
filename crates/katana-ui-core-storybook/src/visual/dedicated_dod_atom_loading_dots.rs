use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const PHASE_PRESET: usize = 1;

const REDUCED_MOTION_PRESET: usize = 2;

const THEME_LABEL_PRESET: usize = 3;

const SPEED_PRESET: usize = 4;

const DOT_COUNT_PRESET: usize = 5;

const TONE_PRESET: usize = 6;

const SIZE_PRESET: usize = 7;

const DOT_BLOCK_COUNT: usize = 5;

const LABEL_COUNT: usize = 2;

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct LoadingDotSnapshot {
    pub(super) rect: Rect,
    pub(super) fill: u32,
}

fn labels(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> [TextSpec; LABEL_COUNT] {
    [
        TextSpec::new(
            m::PX_198,
            m::PX_43,
            m::FONT_9,
            palette.muted,
            motion_label(scenario),
        ),
        TextSpec::new(
            m::PX_34,
            m::PX_82,
            m::FONT_9,
            palette.muted,
            phase_label(scenario),
        ),
    ]
}

fn third_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == REDUCED_MOTION_PRESET {
        return palette.panel;
    }
    common::PURPLE
}

fn first_dot_size(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == PHASE_PRESET || scenario.preset_index == SIZE_PRESET {
        return m::PX_10;
    }
    m::PX_6
}

fn second_size(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == SPEED_PRESET {
        return m::PX_14;
    }
    m::PX_8
}

fn third_size(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == DOT_COUNT_PRESET {
        return m::PX_14;
    }
    m::PX_10
}

fn fourth_size(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == DOT_COUNT_PRESET {
        return m::PX_16;
    }
    m::PX_8
}

fn fourth_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == TONE_PRESET {
        return palette.accent;
    }
    common::WARN
}

fn active_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.has_settings_override() || scenario.screen_state.has_widget_action() {
        return common::SUCCESS;
    }
    if scenario.preset_index == THEME_LABEL_PRESET || scenario.preset_index == TONE_PRESET {
        return common::TOKEN;
    }
    palette.accent
}

fn reduced_motion_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == REDUCED_MOTION_PRESET {
        return common::SUCCESS;
    }
    palette.surface
}

#[path = "dedicated_dod_atom_loading_dots/loading_label_dots.rs"]
mod loading_label_dots;
pub(super) use loading_label_dots::loading_dots;
#[cfg(test)]
pub(super) use loading_label_dots::{
    loading_dot_blocks_for_test, loading_dots_motion_label_for_test,
    loading_dots_phase_label_for_test,
};
use loading_label_dots::{motion_label, phase_label};
