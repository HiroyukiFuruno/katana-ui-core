use super::canvas::Canvas;

use super::ui_tree_canvas_palette::UiTreeCanvasPalette;

#[cfg(test)]
use super::ui_tree_canvas_text_metrics::UiTreeDocumentTypography;

use super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

use super::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::render_model::{UiDimension, UiNode, UiTone};

const ALERT_STRIPE_WIDTH: usize = 5;

const ALERT_PANEL_PADDING_Y: usize = 16;

const QUOTE_STRIPE_WIDTH: usize = 4;

const QUOTE_INDENT: usize = 32;

const CODE_BLOCK_VERTICAL_MARGIN: usize = 14;

const LIST_DEPTH_INDENT: usize = 40;

const LIST_BULLET_X_OFFSET: usize = 14;

const LIST_BULLET_RADIUS: isize = 4;

const LIST_SQUARE_SIZE: usize = 8;

const ALERT_TITLE_TEXT_X_OFFSET: usize = 58;

const ALERT_BODY_TEXT_X_OFFSET: usize = ALERT_ICON_X_OFFSET;

const ALERT_ICON_X_OFFSET: usize = 28;

const ALERT_ICON_Y_OFFSET: usize = 18;

const ALERT_ICON_CENTER: usize = 10;

const NOTE_ICON_RADIUS: usize = 8;

const TIP_ICON_RADIUS: usize = 5;

const DIAGRAM_CONTROL_SPACER_Y_OFFSET: usize = 9;

const DIAGRAM_CONTROL_SPACER_WIDTH: usize = 12;

const DIAGRAM_CONTROL_SPACER_HEIGHT: usize = 1;

const NOTE_ICON_STEM_TOP: usize = 8;

const NOTE_ICON_STEM_BOTTOM: usize = 14;

const NOTE_ICON_DOT_Y: usize = 5;

const NOTE_ICON_DOT_RADIUS: usize = 1;

const TIP_ICON_CENTER_Y: usize = 7;

const TIP_ICON_LINE_START_X: usize = 7;

const TIP_ICON_LINE_END_X: usize = 13;

const TIP_ICON_LINE_Y: usize = 12;

const TIP_ICON_BASE_START_X: usize = 8;

const TIP_ICON_BASE_END_X: usize = 12;

const TIP_ICON_BASE_Y: usize = 15;

const IMPORTANT_ICON_OUTLINE: [(usize, usize); 5] = [(3, 4), (17, 4), (17, 14), (6, 18), (3, 4)];

const WARNING_ICON_OUTLINE: [(usize, usize); 4] =
    [(2, 17), (ALERT_ICON_CENTER, 2), (18, 17), (2, 17)];

const CAUTION_ICON_OUTLINE: [(usize, usize); 7] =
    [(7, 2), (13, 2), (18, 7), (18, 13), (13, 18), (2, 7), (7, 2)];

const IMPORTANT_ICON_STEM_TOP: usize = 7;

const IMPORTANT_ICON_STEM_BOTTOM: usize = 10;

const IMPORTANT_ICON_DOT_Y: usize = 13;

const WARNING_ICON_STEM_TOP: usize = 7;

const WARNING_ICON_STEM_BOTTOM: usize = 11;

const WARNING_ICON_DOT_Y: usize = 14;

const CAUTION_ICON_STEM_TOP: usize = 6;

const CAUTION_ICON_STEM_BOTTOM: usize = 11;

const CAUTION_ICON_DOT_Y: usize = 14;

const ALERT_ICON_DOT_RADIUS: usize = 1;

const CIRCLE_ARC_CLEAR_Y_OFFSET: usize = 7;

const CIRCLE_ARC_CLEAR_EXTRA_WIDTH: usize = 2;

const CIRCLE_ARC_CLEAR_EXTRA_HEIGHT: usize = 3;

const SQUARE_BULLET_X_INSET: usize = 3;

const CIRCLE_SPAN_WIDE_MAX_DY: isize = 2;

const CIRCLE_SPAN_WIDE: isize = 4;

const CIRCLE_SPAN_MID_DY: isize = 3;

const CIRCLE_SPAN_MID: isize = 3;

const CIRCLE_SPAN_NARROW: isize = 1;

const HTML_ALIGNMENT_ORIGIN_OFFSET_PX: isize = 4;

#[path = "ui_tree_canvas_text_role_alert.rs"]
mod alert;

#[path = "ui_tree_canvas_text_role_block.rs"]
mod block;

#[path = "ui_tree_canvas_text_role_geometry.rs"]
mod geometry;

#[path = "ui_tree_canvas_text_role_list.rs"]
mod list;

use alert::alert_accent;

use alert::draw_alert;

use block::{draw_code, draw_heading, draw_media_error, draw_quote, draw_table};

use geometry::{
    code_text_padding_left, dimension_px, list_depth, quote_depth, quote_text_padding_left,
    remaining_width,
};

use list::{draw_filled_bullet, draw_list_marker};

pub(super) struct UiTreeTextRoleRenderer;

#[cfg(test)]
#[path = "ui_tree_canvas_text_role/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_text_role/role_text_aligned.rs"]
mod role_text_aligned;

#[cfg(test)]
use role_text_aligned::html_alignment_origin_offset;
