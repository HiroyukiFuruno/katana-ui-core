use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::dedicated_drag_and_drop_style::{
    indicator_fill, mode_label, payload_label, rail_fill, source_fill, state_label, target_fill,
    target_label,
};

use super::layout_metrics::LayoutRect;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

use super::window_interaction::drag_and_drop_operation::DragAndDropAction;

const SOURCE_X: usize = 42;

const SOURCE_Y: usize = 42;

const SOURCE_WIDTH: usize = 150;

const SOURCE_HEIGHT: usize = 30;

const TARGET_X: usize = 312;

const TARGET_Y: usize = 42;

const TARGET_WIDTH: usize = 166;

const TARGET_HEIGHT: usize = 54;

const PATH_X: usize = 198;

const PATH_Y: usize = 56;

const PATH_WIDTH: usize = 92;

const PATH_HEIGHT: usize = 4;

const INDICATOR_X: usize = 244;

const INDICATOR_Y: usize = 70;

const INDICATOR_WIDTH: usize = 48;

const INDICATOR_HEIGHT: usize = 5;

const RAIL_X: usize = 42;

const RAIL_Y: usize = 104;

const RAIL_WIDTH: usize = 436;

const RAIL_HEIGHT: usize = 8;

const SURFACE_TOKEN_X: usize = 338;

const SURFACE_TOKEN_Y: usize = 20;

const SURFACE_TOKEN_WIDTH: usize = 140;

const SURFACE_TOKEN_HEIGHT: usize = 18;

const TEXT_X_OFFSET: usize = 8;

const CARD_TEXT_Y_OFFSET: usize = 11;

const TARGET_TEXT_Y_OFFSET: usize = 18;

const TOKEN_TEXT_Y_OFFSET: usize = 5;

const STATUS_X: usize = 42;

const STATUS_Y: usize = 118;

const STATUS_GAP: usize = 118;

const STATE_STATUS_INDEX: usize = 2;

const STATE_STATUS_X: usize = STATUS_X + STATUS_GAP * STATE_STATUS_INDEX;

const AUTOSCROLL_EDGE_WIDTH: usize = 48;

const RESIZE_HANDLE_SIZE: usize = 18;

const BLOCK_COUNT: usize = 6;

const LABEL_COUNT: usize = 8;

#[path = "dedicated_drag_and_drop/rect_target.rs"]
mod rect_target;
pub(super) use rect_target::action_at;

#[path = "dedicated_drag_and_drop/spec_drop.rs"]
mod spec_drop;
pub(super) use spec_drop::drag_and_drop;

#[cfg(test)]
pub(super) use rect_target::{
    autoscroll_edge_rect, rail_rect, resize_target_rect, source_rect, target_rect,
};
