use super::{
    Block, Canvas, PAUSED_PRESET, Rect, SIZE_PRESET, SPEED_PRESET, SPINNER_BLOCK_COUNT,
    ScenarioContext, TextRenderer, TextSpec, VisualPalette, common, extra_segment_color,
    extra_segment_width, label_text, leading_color, m, motion_label, purple_color, tick_label,
    token_color, warn_color,
};
#[cfg(test)]
use crate::visual::dedicated_dod_atom_motion::SPINNER_LABEL_COUNT;
#[cfg(test)]
use crate::visual::dedicated_dod_atom_motion::SpinnerBlockSnapshot;

pub(in super::super) fn spinner(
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
        "Spinner",
        &spinner_blocks(palette, scenario),
        &[
            TextSpec::new(
                m::PX_128,
                m::PX_42,
                m::FONT_9,
                palette.muted,
                tick_label(scenario),
            ),
            TextSpec::new(
                m::PX_128,
                m::PX_60,
                m::FONT_9,
                palette.muted,
                motion_label(scenario),
            ),
            TextSpec::new(
                m::PX_128,
                m::PX_78,
                m::FONT_9,
                palette.muted,
                label_text(scenario),
            ),
        ],
    );
}

pub(super) fn spinner_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; SPINNER_BLOCK_COUNT] {
    [
        Block::outlined(
            m::PX_34,
            m::PX_38,
            m::PX_72,
            container_height(scenario),
            container_fill(palette, scenario),
        ),
        Block::new(
            m::PX_62,
            m::PX_40,
            segment_width(scenario),
            m::PX_6,
            leading_color(palette, scenario),
        ),
        Block::new(
            m::PX_70,
            m::PX_47,
            segment_width(scenario),
            m::PX_6,
            token_color(palette, scenario),
        ),
        Block::new(
            m::PX_78,
            m::PX_54,
            segment_width(scenario),
            m::PX_6,
            purple_color(palette, scenario),
        ),
        Block::new(
            m::PX_86,
            m::PX_61,
            segment_width(scenario),
            m::PX_6,
            warn_color(scenario),
        ),
        Block::new(
            m::PX_94,
            m::PX_68,
            extra_segment_width(scenario),
            m::PX_6,
            extra_segment_color(palette, scenario),
        ),
    ]
}

#[cfg(test)]
pub(in super::super) fn spinner_blocks_for_test(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [SpinnerBlockSnapshot; SPINNER_BLOCK_COUNT] {
    [
        SpinnerBlockSnapshot {
            rect: Rect::new(m::PX_34, m::PX_38, m::PX_72, container_height(scenario)),
            fill: container_fill(palette, scenario),
        },
        SpinnerBlockSnapshot {
            rect: Rect::new(m::PX_62, m::PX_40, segment_width(scenario), m::PX_6),
            fill: leading_color(palette, scenario),
        },
        SpinnerBlockSnapshot {
            rect: Rect::new(m::PX_70, m::PX_47, segment_width(scenario), m::PX_6),
            fill: token_color(palette, scenario),
        },
        SpinnerBlockSnapshot {
            rect: Rect::new(m::PX_78, m::PX_54, segment_width(scenario), m::PX_6),
            fill: purple_color(palette, scenario),
        },
        SpinnerBlockSnapshot {
            rect: Rect::new(m::PX_86, m::PX_61, segment_width(scenario), m::PX_6),
            fill: warn_color(scenario),
        },
        SpinnerBlockSnapshot {
            rect: Rect::new(m::PX_94, m::PX_68, extra_segment_width(scenario), m::PX_6),
            fill: extra_segment_color(palette, scenario),
        },
    ]
}

#[cfg(test)]
pub(in super::super) fn spinner_labels_for_test(
    scenario: ScenarioContext<'_>,
) -> [&'static str; SPINNER_LABEL_COUNT] {
    [
        tick_label(scenario),
        motion_label(scenario),
        label_text(scenario),
    ]
}

pub(super) fn container_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == PAUSED_PRESET || scenario.preset_index == SIZE_PRESET {
        return palette.surface;
    }
    palette.panel
}

pub(super) fn container_height(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == SIZE_PRESET {
        return m::PX_56;
    }
    m::PX_50
}

pub(super) fn segment_width(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == SPEED_PRESET {
        return m::PX_22;
    }
    m::PX_16
}
