use super::{
    Block, Canvas, PROGRESS_BLOCK_COUNT, PROGRESS_EMPTY_PRESET, PROGRESS_TRACK_RADIUS, Rect,
    SIZE_PRESET, ScenarioContext, TextRenderer, TextSpec, VisualPalette, common, component_label,
    core_progress_props, indeterminate_track_width, m, percent_label, progress_fill,
    progress_segment_motion_snapshot, segment_fill, segment_x, state_label, track_fill,
};
#[cfg(test)]
use crate::visual::dedicated_dod_atom_progress::PROGRESS_LABEL_COUNT;
#[cfg(test)]
use crate::visual::dedicated_dod_atom_progress::ProgressBlockSnapshot;

pub(in super::super) fn progress(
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
        "ProgressBar",
        &progress_blocks(palette, scenario),
        &[
            TextSpec::new(
                m::PX_20,
                m::PX_26,
                m::FONT_9,
                palette.muted,
                component_label(scenario),
            ),
            TextSpec::new(
                m::PX_278,
                m::PX_46,
                m::FONT_9,
                palette.muted,
                percent_label(scenario),
            ),
            TextSpec::new(
                m::PX_20,
                m::PX_90,
                m::FONT_9,
                palette.muted,
                state_label(scenario),
            ),
        ],
    );
}

pub(super) fn progress_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; PROGRESS_BLOCK_COUNT] {
    [
        Block::rounded_outlined(
            m::PX_20,
            m::PX_44,
            m::PX_244,
            m::PX_18,
            PROGRESS_TRACK_RADIUS,
            track_fill(palette, scenario),
        ),
        Block::rounded(
            m::PX_22,
            m::PX_46,
            progress_width(scenario),
            m::PX_14,
            PROGRESS_TRACK_RADIUS.saturating_sub(2),
            progress_fill(palette, scenario),
        ),
        Block::rounded(
            m::PX_22,
            m::PX_46,
            indeterminate_track_width(scenario),
            m::PX_14,
            PROGRESS_TRACK_RADIUS.saturating_sub(2),
            track_fill(palette, scenario),
        ),
        Block::rounded(
            segment_x(scenario),
            m::PX_46,
            segment_width(scenario),
            m::PX_14,
            PROGRESS_TRACK_RADIUS.saturating_sub(2),
            segment_fill(palette, scenario),
        ),
    ]
}

#[cfg(test)]
pub(in super::super) fn progress_blocks_for_test(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [ProgressBlockSnapshot; PROGRESS_BLOCK_COUNT] {
    [
        ProgressBlockSnapshot {
            rect: Rect::new(m::PX_20, m::PX_44, m::PX_244, m::PX_18),
            fill: track_fill(palette, scenario),
            radius: PROGRESS_TRACK_RADIUS,
        },
        ProgressBlockSnapshot {
            rect: Rect::new(m::PX_22, m::PX_46, progress_width(scenario), m::PX_14),
            fill: progress_fill(palette, scenario),
            radius: PROGRESS_TRACK_RADIUS.saturating_sub(2),
        },
        ProgressBlockSnapshot {
            rect: Rect::new(
                m::PX_22,
                m::PX_46,
                indeterminate_track_width(scenario),
                m::PX_14,
            ),
            fill: track_fill(palette, scenario),
            radius: PROGRESS_TRACK_RADIUS.saturating_sub(2),
        },
        ProgressBlockSnapshot {
            rect: Rect::new(
                segment_x(scenario),
                m::PX_46,
                segment_width(scenario),
                m::PX_14,
            ),
            fill: segment_fill(palette, scenario),
            radius: PROGRESS_TRACK_RADIUS.saturating_sub(2),
        },
    ]
}

#[cfg(test)]
pub(in super::super) fn progress_labels_for_test(
    scenario: ScenarioContext<'_>,
) -> [&'static str; PROGRESS_LABEL_COUNT] {
    [
        component_label(scenario),
        percent_label(scenario),
        state_label(scenario),
    ]
}

pub(super) fn progress_width(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == PROGRESS_EMPTY_PRESET {
        return m::PX_0;
    }
    if scenario.preset_index == SIZE_PRESET {
        return m::PX_230;
    }
    let props = core_progress_props(scenario);
    if !props.determinate {
        return m::PX_0;
    }
    progress_width_for_percent(props.progress_percent)
}

pub(super) fn progress_width_for_percent(percent: u8) -> usize {
    (m::PX_244 * usize::from(percent) / 100).min(m::PX_244)
}

pub(super) fn segment_width(scenario: ScenarioContext<'_>) -> usize {
    progress_segment_motion_snapshot(scenario)
        .map(|it| it.width)
        .unwrap_or(m::PX_0)
}
