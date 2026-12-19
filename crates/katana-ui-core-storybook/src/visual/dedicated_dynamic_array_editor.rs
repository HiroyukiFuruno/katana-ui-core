use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::dedicated_dynamic_array_editor_style::{
    control_fill, reorder_fill, row_fill, row_label, status_label,
};

use super::layout_metrics::LayoutRect;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

use super::window_interaction::dynamic_array_editor_operation::DynamicArrayEditorAction;

pub(super) const ARRAY_EDITOR_X: usize = 30;

pub(super) const ARRAY_EDITOR_Y: usize = 30;

const EDITOR_WIDTH: usize = 300;

const EDITOR_HEIGHT: usize = 98;

const ROW_X: usize = 44;

const ROW_Y: usize = 54;

const ROW_WIDTH: usize = 190;

const ROW_HEIGHT: usize = 18;

const ROW_GAP: usize = 22;

const DRAG_X: usize = 48;

const DRAG_WIDTH: usize = 4;

const ACTION_X: usize = 246;

const ACTION_WIDTH: usize = 58;

const ACTION_HEIGHT: usize = 20;

const REMOVE_ACTION_Y: usize = 78;

const REORDER_ACTION_Y: usize = 102;

const STATUS_X: usize = 338;

const STATUS_Y: usize = 92;

const STATUS_WIDTH: usize = 140;

const STATUS_HEIGHT: usize = 20;

const SURFACE_TOKEN_X: usize = 338;

const SURFACE_TOKEN_Y: usize = 34;

const SURFACE_TOKEN_WIDTH: usize = 140;

const SURFACE_TOKEN_HEIGHT: usize = 18;

const TEXT_X_OFFSET: usize = 8;

const TEXT_Y_OFFSET: usize = 5;

const TOKEN_TEXT_Y_OFFSET: usize = 5;

const BLOCK_COUNT: usize = 13;

const LABEL_COUNT: usize = 9;

pub(super) fn action_at(
    origin_x: usize,
    origin_y: usize,
    x: usize,
    y: usize,
) -> Option<DynamicArrayEditorAction> {
    if action_rect(origin_x, origin_y, ROW_Y).contains(x, y) {
        return Some(DynamicArrayEditorAction::Add);
    }
    if action_rect(origin_x, origin_y, REMOVE_ACTION_Y).contains(x, y) {
        return Some(DynamicArrayEditorAction::Remove);
    }
    if action_rect(origin_x, origin_y, REORDER_ACTION_Y).contains(x, y) {
        return Some(DynamicArrayEditorAction::Reorder);
    }
    None
}

fn drag_block(palette: &VisualPalette, scenario: ScenarioContext<'_>, row: usize) -> Block {
    Block::new(
        DRAG_X,
        row_y(row) + m::PX_4,
        DRAG_WIDTH,
        ROW_HEIGHT - m::PX_8,
        reorder_fill(palette, scenario),
    )
}

fn action_rect(origin_x: usize, origin_y: usize, y: usize) -> LayoutRect {
    LayoutRect::new(
        origin_x + ACTION_X,
        origin_y + y,
        ACTION_WIDTH,
        ACTION_HEIGHT,
    )
}

#[path = "dedicated_dynamic_array_editor/block_row_editor.rs"]
mod block_row_editor;
pub(super) use block_row_editor::dynamic_array_editor;
use block_row_editor::row_y;
