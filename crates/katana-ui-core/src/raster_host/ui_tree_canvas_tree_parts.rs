use super::canvas::Canvas;

use katana_ui_core::molecule::TreeView;

use katana_ui_core::render_model::UiTreeNodeKind;

pub(super) const ROW_HEIGHT: usize = TreeView::row_height() as usize;

pub(super) const TEXT_SIZE: f32 = 13.0;

pub(super) const NODE_GAP: usize = 8;

pub(super) const INDENT: usize = TreeView::indent_width() as usize;

const DISCLOSURE_WIDTH: usize = TreeView::disclosure_width() as usize;

const DISCLOSURE_GAP: usize = TreeView::disclosure_gap() as usize;

const ICON_WIDTH: usize = TreeView::icon_width() as usize;

const ICON_GAP: usize = TreeView::icon_gap() as usize;

const ICON_TOP_OFFSET: usize = 3;

const LINE_OFFSET: usize = 6;

const DISCLOSURE_EXPANDED_BAR_X: usize = 3;

const DISCLOSURE_EXPANDED_BAR_Y: usize = 10;

const DISCLOSURE_EXPANDED_BAR_WIDTH: usize = 7;

const DISCLOSURE_EXPANDED_BAR_HEIGHT: usize = 2;

const DISCLOSURE_EXPANDED_STEM_X: usize = 5;

const DISCLOSURE_EXPANDED_STEM_Y: usize = 12;

const DISCLOSURE_EXPANDED_STEM_WIDTH: usize = 3;

const DISCLOSURE_COLLAPSED_STEM_Y: usize = 6;

const DISCLOSURE_COLLAPSED_STEM_HEIGHT: usize = 8;

const DISCLOSURE_COLLAPSED_TICK_X: usize = 7;

const DISCLOSURE_COLLAPSED_UPPER_TICK_Y: usize = 8;

const DISCLOSURE_COLLAPSED_LOWER_TICK_Y: usize = 10;

const FOLDER_BODY_X: usize = 1;

const FOLDER_BODY_Y: usize = 5;

const FOLDER_BODY_WIDTH: usize = 14;

const FOLDER_BODY_HEIGHT: usize = 10;

const FOLDER_TAB_X: usize = 3;

const FOLDER_TAB_Y: usize = 2;

const FOLDER_TAB_WIDTH: usize = 8;

const FOLDER_TAB_HEIGHT: usize = 5;

const FOLDER_OPEN_LIP_X: usize = 2;

const FOLDER_OPEN_LIP_Y: usize = 13;

const FOLDER_OPEN_LIP_WIDTH: usize = 12;

const FOLDER_OPEN_LIP_HEIGHT: usize = 2;

const FILE_BODY_X: usize = 3;

const FILE_BODY_Y: usize = 1;

const FILE_BODY_WIDTH: usize = 10;

const FILE_BODY_HEIGHT: usize = 14;

const FILE_CORNER_X: usize = 10;

const FILE_CORNER_Y: usize = 2;

const FILE_CORNER_SIZE: usize = 3;

const MARKDOWN_LEFT_STEM_X: usize = 5;

const MARKDOWN_RIGHT_STEM_X: usize = 8;

const MARKDOWN_STEM_Y: usize = 6;

const MARKDOWN_STEM_WIDTH: usize = 2;

const MARKDOWN_STEM_HEIGHT: usize = 6;

const MARKDOWN_BRIDGE_X: usize = 6;

const MARKDOWN_BRIDGE_Y: usize = 7;

const MARKDOWN_BRIDGE_WIDTH: usize = 3;

const MARKDOWN_BRIDGE_HEIGHT: usize = 2;

const IMAGE_FRAME_X: usize = 2;

const IMAGE_FRAME_Y: usize = 2;

const IMAGE_FRAME_SIZE: usize = 13;

const IMAGE_DOT_X: usize = 5;

const IMAGE_DOT_Y: usize = 5;

const IMAGE_DOT_SIZE: usize = 2;

const IMAGE_BASE_X: usize = 4;

const IMAGE_BASE_Y: usize = 11;

const IMAGE_BASE_WIDTH: usize = 10;

const IMAGE_BASE_HEIGHT: usize = 2;

const IMAGE_PEAK_X: usize = 7;

const IMAGE_PEAK_Y: usize = 9;

const IMAGE_PEAK_WIDTH: usize = 4;

const IMAGE_PEAK_HEIGHT: usize = 2;

#[path = "ui_tree_canvas_tree_parts/draw.rs"]
mod draw;
use draw::{draw_disclosure, draw_image_icon};

#[path = "ui_tree_canvas_tree_parts/draw_x_affordance.rs"]
mod draw_x_affordance;
pub(super) use draw_x_affordance::{
    content_x, draw_affordance, label_x, line_x, row_background_width,
};
