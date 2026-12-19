use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const SHAPE_PRESET: usize = 0;

const TEXT_LINES_PRESET: usize = 1;

const LAST_LINE_RATIO_PRESET: usize = 2;

const LINE_THICKNESS_PRESET: usize = 3;

const SIZE_PRESET: usize = 4;

const ANIMATION_PRESET: usize = 5;

const TONE_PRESET: usize = 6;

const RADIUS_PRESET: usize = 7;

const REDUCED_MOTION_PRESET: usize = 8;

const A11Y_PRESET: usize = 9;

const ASPECT_RATIO_PRESET: usize = 10;

const BLOCK_COUNT: usize = 5;

const LABEL_COUNT: usize = 2;

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SkeletonBlockSnapshot {
    pub(super) rect: Rect,
    pub(super) fill: u32,
}

#[path = "dedicated_dod_atom_skeleton/fill_height_secondary.rs"]
mod fill_height_secondary;
use fill_height_secondary::{
    avatar_fill, avatar_size, primary_fill, primary_height, secondary_fill, secondary_height,
    secondary_width, shape_label, status_fill, status_width, tertiary_fill, tertiary_height,
    tertiary_width,
};

#[path = "dedicated_dod_atom_skeleton/skeleton_blocks_label.rs"]
mod skeleton_blocks_label;
pub(super) use skeleton_blocks_label::skeleton;
#[cfg(test)]
pub(super) use skeleton_blocks_label::{skeleton_blocks_for_test, skeleton_motion_label_for_test};
