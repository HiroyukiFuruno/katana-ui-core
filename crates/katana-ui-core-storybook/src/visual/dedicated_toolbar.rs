use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect};

use super::dedicated_dod_metrics as m;

use super::dedicated_toolbar_labels;

use super::dedicated_toolbar_style::{
    accelerator_fill, action_fill, bar_fill, density_fill, more_fill, split_fill,
};

use super::layout_metrics::LayoutRect;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

pub(super) const BAR_X: usize = 44;

pub(super) const BAR_Y: usize = 42;

pub(super) const BAR_WIDTH: usize = 390;

const BAR_HEIGHT: usize = 40;

pub(super) const SAVE_X: usize = 58;

pub(super) const SEARCH_X: usize = 160;

pub(super) const EXPORT_X: usize = 240;

pub(super) const MORE_X: usize = 334;

pub(super) const ACTION_Y: usize = 50;

const ACTION_WIDTH: usize = 70;

const ACTION_HEIGHT: usize = 22;

pub(super) const SPLIT_X: usize = 128;

const SPLIT_WIDTH: usize = 20;

const MORE_WIDTH: usize = 64;

pub(super) const KEYCAP_X: usize = 58;

pub(super) const KEYCAP_Y: usize = 94;

const KEYCAP_WIDTH: usize = 72;

const KEYCAP_HEIGHT: usize = 20;

pub(super) const STATUS_X: usize = 148;

pub(super) const STATUS_Y: usize = 94;

const STATUS_WIDTH: usize = 180;

const STATUS_HEIGHT: usize = 20;

pub(super) const DENSITY_X: usize = 344;

pub(super) const DENSITY_Y: usize = 94;

const DENSITY_WIDTH: usize = 76;

const DENSITY_HEIGHT: usize = 20;

pub(super) const LABEL_X_OFFSET: usize = 8;

pub(super) const LABEL_Y_OFFSET: usize = 7;

pub(super) const STATUS_TEXT_Y_OFFSET: usize = 6;

const BLOCK_COUNT: usize = 9;

pub(super) const LABEL_COUNT: usize = 8;

const SAVE_ACTION_INDEX: usize = 0;

const SPLIT_ACTION_INDEX: usize = 1;

const SEARCH_ACTION_INDEX: usize = 2;

const EXPORT_ACTION_INDEX: usize = 3;

const MORE_ACTION_INDEX: usize = 4;

const ACTION_COUNT: usize = 5;

const ACTION_BLOCK_COUNT: usize = 5;

const STATUS_BLOCK_COUNT: usize = 3;

pub(super) fn action_index_at(
    origin_x: usize,
    origin_y: usize,
    x: usize,
    y: usize,
) -> Option<usize> {
    (0..ACTION_COUNT).find(|&index| action_layout_rect(origin_x, origin_y, index).contains(x, y))
}

fn action_layout_rect(origin_x: usize, origin_y: usize, index: usize) -> LayoutRect {
    let rect = action_rect(index);
    LayoutRect::new(
        origin_x + rect.x,
        origin_y + rect.y,
        rect.width,
        rect.height,
    )
}

#[cfg(test)]
mod tests {
    use super::{action_rect, action_rect_for_test};

    #[test]
    fn out_of_range_actions_are_rejected_or_use_safe_geometry() {
        assert_eq!(None, action_rect_for_test(usize::MAX));
        assert_eq!(action_rect(0), action_rect(usize::MAX));
    }
}

#[path = "dedicated_toolbar/toolbar_action_blocks.rs"]
mod toolbar_action_blocks;
use toolbar_action_blocks::action_rect;
pub(super) use toolbar_action_blocks::{action_rect_for_test, toolbar};
