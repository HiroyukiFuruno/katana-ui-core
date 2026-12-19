use super::canvas::Canvas;

use super::ui_tree_canvas::UiTreeCanvasRenderer;

use super::ui_tree_canvas_palette::UiTreeCanvasPalette;

use super::ui_tree_canvas_text_wrap_support::{
    diff_in_rect, pixel_at, range_has_content, rect_has_content, render_area,
};

use super::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::atom::Text;

use katana_ui_core::layout::Column;

use katana_ui_core::render_model::{
    UiCommonProps, UiDimension, UiEdgeInsets, UiNode, UiNodeKind, UiScrollAreaProps, UiTextSpan,
    UiTextWrapMode, UiTree, UiVisualRole,
};

use katana_ui_core::theme::ThemeSnapshot;

const WRAP_VIEWPORT_WIDTH: usize = 180;

const WRAP_VIEWPORT_HEIGHT: usize = 80;

const WRAP_SCROLL_OFFSET_Y: u32 = 42;

const WRAP_CONTENT_HEIGHT: u32 = 90;

const WRAP_SPACER_HEIGHT: u16 = 22;

const WRAP_TARGET_HEIGHT: u16 = 40;

#[path = "ui_tree_canvas_text_wrap_tests/hover_below_clipped.rs"]
mod hover_below_clipped;
use hover_below_clipped::scrolled_hover_target_tree;

#[path = "ui_tree_canvas_text_wrap_tests/text_area_child.rs"]
mod text_area_child;
