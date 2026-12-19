use super::{
    Block, Canvas, DOT_BLOCK_COUNT, DOT_COUNT_PRESET, PHASE_PRESET, REDUCED_MOTION_PRESET, Rect,
    SIZE_PRESET, SPEED_PRESET, ScenarioContext, THEME_LABEL_PRESET, TONE_PRESET, TextRenderer,
    VisualPalette, active_color, common, first_dot_size, fourth_color, fourth_size, labels, m,
    reduced_motion_fill, second_size, third_color, third_size,
};
#[cfg(test)]
use crate::visual::dedicated_dod_atom_loading_dots::LoadingDotSnapshot;

pub(in super::super) fn loading_dots(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::preview(
        canvas,
        text,
        palette,
        Rect::new(x, y, m::PX_0, m::PX_0),
        "LoadingDots",
        &dot_blocks(palette, scenario),
        &labels(palette, scenario),
    );
}

pub(super) fn dot_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; DOT_BLOCK_COUNT] {
    let first_size = first_dot_size(scenario);

    [
        Block::new(
            m::PX_32,
            m::PX_48,
            first_size,
            first_size,
            active_color(palette, scenario),
        ),
        Block::new(
            m::PX_56,
            second_dot_y(scenario),
            second_size(scenario),
            m::PX_8,
            common::TOKEN,
        ),
        Block::new(
            m::PX_80,
            m::PX_48,
            third_size(scenario),
            third_size(scenario),
            third_color(palette, scenario),
        ),
        Block::new(
            m::PX_104,
            m::PX_45,
            fourth_size(scenario),
            m::PX_8,
            fourth_color(palette, scenario),
        ),
        Block::outlined(
            m::PX_188,
            m::PX_38,
            m::PX_96,
            m::PX_20,
            reduced_motion_fill(palette, scenario),
        ),
    ]
}

#[cfg(test)]
pub(in super::super) fn loading_dot_blocks_for_test(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [LoadingDotSnapshot; DOT_BLOCK_COUNT] {
    [
        LoadingDotSnapshot {
            rect: Rect::new(
                m::PX_32,
                m::PX_48,
                first_dot_size(scenario),
                first_dot_size(scenario),
            ),
            fill: active_color(palette, scenario),
        },
        LoadingDotSnapshot {
            rect: Rect::new(
                m::PX_56,
                second_dot_y(scenario),
                second_size(scenario),
                m::PX_8,
            ),
            fill: common::TOKEN,
        },
        LoadingDotSnapshot {
            rect: Rect::new(
                m::PX_80,
                m::PX_48,
                third_size(scenario),
                third_size(scenario),
            ),
            fill: third_color(palette, scenario),
        },
        LoadingDotSnapshot {
            rect: Rect::new(m::PX_104, m::PX_45, fourth_size(scenario), m::PX_8),
            fill: fourth_color(palette, scenario),
        },
        LoadingDotSnapshot {
            rect: Rect::new(m::PX_188, m::PX_38, m::PX_96, m::PX_20),
            fill: reduced_motion_fill(palette, scenario),
        },
    ]
}

#[cfg(test)]
pub(in super::super) fn loading_dots_phase_label_for_test(
    scenario: ScenarioContext<'_>,
) -> &'static str {
    phase_label(scenario)
}

#[cfg(test)]
pub(in super::super) fn loading_dots_motion_label_for_test(
    scenario: ScenarioContext<'_>,
) -> &'static str {
    motion_label(scenario)
}

pub(super) fn second_dot_y(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == PHASE_PRESET || scenario.preset_index == SPEED_PRESET {
        return m::PX_48;
    }
    m::PX_45
}

pub(super) fn motion_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == REDUCED_MOTION_PRESET {
        return "reduced motion on";
    }
    "reduced motion"
}

pub(super) fn phase_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == PHASE_PRESET || scenario.screen_state.has_widget_action() {
        return "phase=4 speed=fast label=Loading";
    }
    if scenario.preset_index == THEME_LABEL_PRESET {
        return "phase=3 speed=fast theme=accent";
    }
    if scenario.preset_index == SPEED_PRESET {
        return "speed=96ms";
    }
    if scenario.preset_index == DOT_COUNT_PRESET {
        return "dot_count=5";
    }
    if scenario.preset_index == TONE_PRESET {
        return "tone=accent";
    }
    if scenario.preset_index == SIZE_PRESET {
        return "size=large";
    }
    "phase=3 speed=fast label=Loading"
}
