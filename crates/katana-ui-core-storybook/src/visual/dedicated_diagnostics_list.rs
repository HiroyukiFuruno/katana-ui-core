use super::canvas::Canvas;

use super::dedicated_diagnostics_list_style::{
    header_label, preview_fill, range_width, row_fill, row_label, severity_fill, status_label,
};

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

pub(super) const DIAGNOSTICS_X: usize = 30;

pub(super) const DIAGNOSTICS_Y: usize = 28;

const LIST_WIDTH: usize = 300;

const LIST_HEIGHT: usize = 102;

const HEADER_HEIGHT: usize = 22;

const HEADER_LABEL_X: usize = 42;

const HEADER_LABEL_Y: usize = 36;

const ROW_X: usize = 42;

const ROW_Y: usize = 58;

const ROW_WIDTH: usize = 236;

const ROW_HEIGHT: usize = 16;

const ROW_GAP: usize = 20;

const SEVERITY_WIDTH: usize = 4;

const PREVIEW_X: usize = 286;

const PREVIEW_Y: usize = 58;

const PREVIEW_WIDTH: usize = 30;

const PREVIEW_HEIGHT: usize = 56;

const RANGE_X: usize = 42;

const RANGE_Y: usize = 118;

const RANGE_HEIGHT: usize = 4;

const STATUS_X: usize = 338;

const STATUS_Y: usize = 92;

const STATUS_WIDTH: usize = 140;

const STATUS_HEIGHT: usize = 20;

const SURFACE_TOKEN_X: usize = 338;

const SURFACE_TOKEN_Y: usize = 34;

const SURFACE_TOKEN_WIDTH: usize = 140;

const SURFACE_TOKEN_HEIGHT: usize = 18;

const TEXT_X_OFFSET: usize = 8;

const ROW_TEXT_Y_OFFSET: usize = 5;

const STATUS_TEXT_Y_OFFSET: usize = 6;

const TOKEN_TEXT_Y_OFFSET: usize = 5;

const BLOCK_COUNT: usize = 12;

const LABEL_COUNT: usize = 7;

const ROW_COUNT: usize = 3;

fn severity_block(scenario: ScenarioContext<'_>, row: usize) -> Block {
    Block::new(
        ROW_X,
        row_y(row),
        SEVERITY_WIDTH,
        ROW_HEIGHT,
        severity_fill(scenario, row),
    )
}

#[path = "dedicated_diagnostics_list/surface_row_list.rs"]
mod surface_row_list;
pub(super) use surface_row_list::diagnostics_list;
use surface_row_list::row_y;
