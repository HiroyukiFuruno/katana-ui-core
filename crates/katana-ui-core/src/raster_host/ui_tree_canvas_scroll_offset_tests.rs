use super::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};

use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;

use katana_ui_core::layout::{Column, Length};

use katana_ui_core::render_model::{
    UiDimension, UiNode, UiNodeKind, UiScrollAreaProps, UiTextProps, UiTextWrapMode,
};

use katana_ui_core::theme::ThemeSnapshot;

const SCROLL_TEST_VIEWPORT_WIDTH: usize = 240;

const SCROLL_TEST_ROW_HEIGHT: u16 = 24;

const SCROLL_TEST_ROW_OFFSET_Y: u32 = 24;

const SCROLL_TEST_DOUBLE_ROW_HEIGHT: usize = 48;

const SCROLL_TEST_THREE_ROW_HEIGHT: u32 = 72;

const SCROLL_TEST_GAP_HEIGHT: f32 = 12.0;

const SCROLL_TEST_GAP_VIEWPORT_HEIGHT: usize = 12;

const SCROLL_TEST_GAP_CONTENT_HEIGHT: u32 = 60;

const SCROLL_TEST_PRIMARY_VIEWPORT_HEIGHT: usize = 36;

#[path = "ui_tree_canvas_scroll_offset_tests/scroll_lines_pixel.rs"]
mod scroll_lines_pixel;
use scroll_lines_pixel::{count_pixel, max_horizontal_color_run};

#[path = "ui_tree_canvas_scroll_offset_tests/area_scroll_text.rs"]
mod area_scroll_text;
use area_scroll_text::role_text;
