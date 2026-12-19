use super::{
    A11Y_PRESET, ANIMATION_PRESET, ASPECT_RATIO_PRESET, BLOCK_COUNT, Block, Canvas, LABEL_COUNT,
    LAST_LINE_RATIO_PRESET, RADIUS_PRESET, REDUCED_MOTION_PRESET, Rect, SHAPE_PRESET, SIZE_PRESET,
    ScenarioContext, TONE_PRESET, TextRenderer, TextSpec, VisualPalette, avatar_fill, avatar_size,
    common, m, primary_fill, primary_height, secondary_fill, secondary_height, secondary_width,
    shape_label, status_fill, status_width, tertiary_fill, tertiary_height, tertiary_width,
};
#[cfg(test)]
use crate::visual::dedicated_dod_atom_skeleton::SkeletonBlockSnapshot;

pub(in super::super) fn skeleton(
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
        "Skeleton loader",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    [
        Block::outlined(
            m::PX_18,
            m::PX_34,
            primary_width(scenario),
            primary_height(scenario),
            primary_fill(palette, scenario),
        ),
        Block::new(
            m::PX_18,
            m::PX_60,
            secondary_width(scenario),
            secondary_height(scenario),
            secondary_fill(palette, scenario),
        ),
        Block::new(
            m::PX_18,
            m::PX_80,
            tertiary_width(scenario),
            tertiary_height(scenario),
            tertiary_fill(palette, scenario),
        ),
        Block::outlined(
            m::PX_258,
            m::PX_34,
            avatar_size(scenario),
            avatar_size(scenario),
            avatar_fill(palette, scenario),
        ),
        Block::new(
            m::PX_258,
            m::PX_88,
            status_width(scenario),
            m::PX_10,
            status_fill(palette, scenario),
        ),
    ]
}

#[cfg(test)]
pub(in super::super) fn skeleton_blocks_for_test(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [SkeletonBlockSnapshot; BLOCK_COUNT] {
    [
        SkeletonBlockSnapshot {
            rect: Rect::new(
                m::PX_18,
                m::PX_34,
                primary_width(scenario),
                primary_height(scenario),
            ),
            fill: primary_fill(palette, scenario),
        },
        SkeletonBlockSnapshot {
            rect: Rect::new(
                m::PX_18,
                m::PX_60,
                secondary_width(scenario),
                secondary_height(scenario),
            ),
            fill: secondary_fill(palette, scenario),
        },
        SkeletonBlockSnapshot {
            rect: Rect::new(
                m::PX_18,
                m::PX_80,
                tertiary_width(scenario),
                tertiary_height(scenario),
            ),
            fill: tertiary_fill(palette, scenario),
        },
        SkeletonBlockSnapshot {
            rect: Rect::new(
                m::PX_258,
                m::PX_34,
                avatar_size(scenario),
                avatar_size(scenario),
            ),
            fill: avatar_fill(palette, scenario),
        },
        SkeletonBlockSnapshot {
            rect: Rect::new(m::PX_258, m::PX_88, status_width(scenario), m::PX_10),
            fill: status_fill(palette, scenario),
        },
    ]
}

#[cfg(test)]
pub(in super::super) fn skeleton_motion_label_for_test(
    scenario: ScenarioContext<'_>,
) -> &'static str {
    motion_label(scenario)
}

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    [
        TextSpec::new(
            m::PX_34,
            m::PX_104,
            m::FONT_9,
            palette.muted,
            shape_label(scenario),
        ),
        TextSpec::new(
            m::PX_198,
            m::PX_104,
            m::FONT_9,
            palette.muted,
            motion_label(scenario),
        ),
    ]
}

pub(super) fn primary_width(scenario: ScenarioContext<'_>) -> usize {
    match scenario.preset_index {
        SHAPE_PRESET => m::PX_134,
        LAST_LINE_RATIO_PRESET => m::PX_166,
        SIZE_PRESET => m::PX_258,
        ASPECT_RATIO_PRESET => m::PX_188,
        _ => m::PX_214,
    }
}

pub(super) fn motion_label(scenario: ScenarioContext<'_>) -> &'static str {
    match scenario.preset_index {
        ANIMATION_PRESET => "animation=wave",
        TONE_PRESET => "tone=accent",
        RADIUS_PRESET => "radius=14",
        REDUCED_MOTION_PRESET => "reduced motion=true",
        A11Y_PRESET => "a11y label set",
        _ => "animation=shimmer",
    }
}
