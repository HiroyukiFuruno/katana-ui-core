use super::canvas::Canvas;

use super::dedicated_breadcrumb_style::{
    active_index, bar_fill, crumb_fill, crumb_text, overflow_fill, state_label, theme_line_fill,
};

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::layout_metrics::LayoutRect;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

pub(super) const BAR_X: usize = 38;

pub(super) const BAR_Y: usize = 46;

pub(super) const BAR_WIDTH: usize = 404;

const BAR_HEIGHT: usize = 34;

const ROOT_CRUMB_INDEX: usize = 0;

const SRC_CRUMB_INDEX: usize = 1;

const FILE_CRUMB_INDEX: usize = 2;

const ROOT_X: usize = 54;

const SRC_X: usize = 150;

const FILE_X: usize = 246;

const CRUMB_Y: usize = 52;

const CRUMB_WIDTH: usize = 78;

const CRUMB_HEIGHT: usize = 22;

const OVERFLOW_X: usize = 344;

const OVERFLOW_Y: usize = 52;

const OVERFLOW_WIDTH: usize = 64;

const OVERFLOW_HEIGHT: usize = 22;

const STATUS_X: usize = 54;

const STATUS_Y: usize = 94;

const STATUS_WIDTH: usize = 170;

const STATUS_HEIGHT: usize = 20;

const LINE_Y: usize = CRUMB_Y + CRUMB_HEIGHT - 3;

const LINE_HEIGHT: usize = 3;

const LABEL_X_OFFSET: usize = 8;

const LABEL_Y_OFFSET: usize = 7;

const STATUS_TEXT_Y_OFFSET: usize = 6;

const PATH_LABEL_X_OFFSET: usize = 92;

const BLOCK_COUNT: usize = 8;

const LABEL_COUNT: usize = 6;

pub(super) fn crumb_rect_from_origin(origin_x: usize, origin_y: usize, index: usize) -> LayoutRect {
    let x = match index {
        ROOT_CRUMB_INDEX => ROOT_X,
        SRC_CRUMB_INDEX => SRC_X,
        FILE_CRUMB_INDEX => FILE_X,
        _ => FILE_X,
    };
    LayoutRect::new(origin_x + x, origin_y + CRUMB_Y, CRUMB_WIDTH, CRUMB_HEIGHT)
}

#[path = "dedicated_breadcrumb/crumb_line_rect.rs"]
mod crumb_line_rect;
pub(super) use crumb_line_rect::{breadcrumb, file_crumb_rect, root_crumb_rect, src_crumb_rect};
