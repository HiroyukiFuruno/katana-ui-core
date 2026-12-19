use crate::test_assert::KucTestExpect;

use crate::visual::canvas::Canvas;

use crate::visual::ui_tree_canvas::UiTreeCanvasRenderer;

use crate::visual::ui_tree_canvas_palette::UiTreeCanvasPalette;

use crate::visual::ui_tree_canvas_tests::foreground_pixels_in_rows;

use crate::visual::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiTextProps, UiTextSpan};

use katana_ui_core::theme::ThemeSnapshot;

const RGB_MASK: u32 = 0x00ff_ffff;

const DOCUMENT_BODY_FONT_SIZE: f32 = 14.0;

const DOCUMENT_BODY_FONT_WEIGHT: u16 = 400;

const COMPACT_HEADING_ROLE: &str = "heading-3";

const COMPACT_HEADING_WIDTH: usize = 360;

const COMPACT_HEADING_HEIGHT: usize = 60;

const COMPACT_HEADING_NODE_HEIGHT: u16 = 30;

const COMPACT_STACK_WIDTH: usize = 260;

const COMPACT_STACK_HEIGHT: usize = 80;

const BODY_ROW_HEIGHT: u16 = 23;

const DESCENDER_SCAN_START_Y: usize = 26;

const DESCENDER_SCAN_END_Y: usize = 30;

const MIN_DESCENDER_PIXEL_DELTA: usize = 4;

const SPAN_WIDTH_TOLERANCE: usize = 2;

fn foreground_bounds(canvas: &Canvas, palette: UiTreeCanvasPalette) -> Option<(usize, usize)> {
    let mut min_x = usize::MAX;
    let mut max_x = 0usize;
    let mut min_y = usize::MAX;
    let mut max_y = 0usize;
    let width = canvas.width();
    for y in 0..canvas.height() {
        for x in 0..width {
            let pixel = canvas.pixels()[y.saturating_mul(width).saturating_add(x)] & RGB_MASK;
            if pixel != (palette.background & RGB_MASK) {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    }
    if min_x == usize::MAX {
        return None;
    }
    Some((
        max_x.saturating_sub(min_x).saturating_add(1),
        max_y.saturating_sub(min_y).saturating_add(1),
    ))
}

#[path = "ui_tree_canvas_compact_heading_tests/compact_heading_canvas.rs"]
mod compact_heading_canvas;
