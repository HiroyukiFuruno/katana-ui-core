use super::canvas::Canvas;

use super::text::TextRenderer;

use super::ui_tree_canvas_hit_metrics::dimension_px;

use super::ui_tree_canvas_hover::UiTreeCanvasHover;

use super::ui_tree_canvas_palette::UiTreeCanvasPalette;

use katana_ui_core::render_model::UiNode;

const TEXT_HEIGHT: usize = 20;

const TEXT_SIZE: f32 = 14.0;

const CHECKBOX_SIZE: usize = 16;

const CHECKBOX_INSET: usize = 2;

const CHECKBOX_LABEL_GAP: usize = 8;

const CHECKBOX_MARK_COLOR: u32 = 0x00ff_ffff;

const MARK_UNIT_DENOMINATOR: usize = 16;

const MARK_QUARTER_UNITS: usize = 4;

const DONE_MARK_KNEE_X_UNITS: usize = 7;

const DONE_MARK_LEFT_Y_UNITS: usize = 9;

const MARK_THREE_QUARTER_UNITS: usize = 12;

const CHECKBOX_STROKE_DIVISOR: usize = 8;

const MIN_CHECKBOX_STROKE: usize = 2;

pub(super) struct UiTreeCheckboxRenderer;

fn draw_blocked_mark(canvas: &mut Canvas, x: usize, y: usize, size: usize, color: u32) {
    let stroke = mark_stroke(size);
    canvas.fill_rect(
        x + scaled_mark_coord(size, MARK_QUARTER_UNITS),
        y + size.saturating_sub(stroke) / 2,
        size / 2,
        stroke,
        color,
    );
}

fn draw_line(
    canvas: &mut Canvas,
    start: (usize, usize),
    end: (usize, usize),
    size: usize,
    color: u32,
) {
    let dx = end.0 as isize - start.0 as isize;
    let dy = end.1 as isize - start.1 as isize;
    let steps = dx.unsigned_abs().max(dy.unsigned_abs()).max(1);
    let stroke = mark_stroke(size);
    for step in 0..=steps {
        let x = start.0 as isize + dx * step as isize / steps as isize;
        let y = start.1 as isize + dy * step as isize / steps as isize;
        let x = x.max(0) as usize;
        let y = y.max(0) as usize;
        canvas.fill_rect(x, y, stroke, stroke, color);
    }
}

fn mark_stroke(size: usize) -> usize {
    (size / CHECKBOX_STROKE_DIVISOR).max(MIN_CHECKBOX_STROKE)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CheckboxMark {
    Done,
    Progress,
    Blocked,
}

#[cfg(test)]
#[path = "ui_tree_canvas_checkbox/ui_tree_canvas_checkbox_tests.rs"]
mod tests;

#[path = "ui_tree_canvas_checkbox/checkbox_mark_draw.rs"]
mod checkbox_mark_draw;
use checkbox_mark_draw::scaled_mark_coord;
#[cfg(test)]
use checkbox_mark_draw::{checkbox_mark, checkbox_mark_color, draw_box, draw_mark};
pub(super) use checkbox_mark_draw::{checkbox_row_height, checkbox_row_width};
