use super::canvas::Canvas;

use super::dedicated_dod_atom_progress_motion::progress_segment_motion_snapshot;

use super::dedicated_dod_atom_progress_props::{
    component_label, core_progress_props, progress_has_segment_count_preset,
    progress_has_speed_preset,
};

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const PROGRESS_EMPTY_PRESET: usize = 2;

const PROGRESS_THEME_PRESET: usize = 3;

const SEGMENT_COUNT_PRESET: usize = 5;

const REDUCED_MOTION_PRESET: usize = 6;

const TONE_PRESET: usize = 7;

const SIZE_PRESET: usize = 8;

const PROGRESS_BLOCK_COUNT: usize = 4;

const PROGRESS_TRACK_RADIUS: usize = 9;

const PROGRESS_EMPTY_PERCENT: u8 = 0;

const PROGRESS_DEFAULT_PERCENT: u8 = 65;

const PROGRESS_CHANGED_PERCENT: u8 = 82;

const PROGRESS_MAX_PERCENT: u8 = 99;

#[cfg(test)]
const PROGRESS_LABEL_COUNT: usize = 3;

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ProgressBlockSnapshot {
    pub(super) rect: Rect,
    pub(super) fill: u32,
    pub(super) radius: usize,
}

#[cfg(test)]
mod tests {

    #[test]
    fn progress_unknown_percent_uses_changed_label() {
        assert_eq!("changed%", super::fill_segment_label::percent_label_for_value(1));
    }
}

#[path = "dedicated_dod_atom_progress/fill_segment_label.rs"]
mod fill_segment_label;
use fill_segment_label::{
    indeterminate_track_width, percent_label, progress_fill, segment_fill, segment_x, state_label,
    track_fill,
};

#[path = "dedicated_dod_atom_progress/progress_width_blocks.rs"]
mod progress_width_blocks;
pub(super) use progress_width_blocks::progress;
#[cfg(test)]
pub(super) use progress_width_blocks::{progress_blocks_for_test, progress_labels_for_test};
