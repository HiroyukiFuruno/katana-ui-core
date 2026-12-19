use super::canvas::Canvas;

use super::text::TextRenderer;

use super::ui_tree_canvas_hit_metrics::dimension_px;

use super::ui_tree_canvas_hover::UiTreeCanvasHover;

use super::ui_tree_canvas_palette::UiTreeCanvasPalette;

use katana_ui_core::render_model::UiNode;

const TEXT_HEIGHT: usize = 20;

const TEXT_SIZE: f32 = 14.0;

const INPUT_WIDTH: usize = 132;

const CONTROL_HEIGHT: usize = 18;

const INPUT_TEXT_X_PADDING: usize = 6;

const INPUT_TEXT_Y_PADDING: usize = 3;

const SELECT_ARROW_RIGHT_INSET: usize = 14;

const SELECT_ARROW_SIZE: usize = 6;

const LABEL_COLUMN_WIDTH: usize = 112;

pub(super) struct UiTreeEntryRenderer;

fn input_x(
    canvas: &mut Canvas,
    text: &TextRenderer,
    node: &UiNode,
    x: usize,
    y: usize,
    palette: UiTreeCanvasPalette,
    show_label: bool,
) -> usize {
    if !show_label {
        return x;
    }
    text.draw(canvas, &node.props().label, x, y, TEXT_SIZE, palette.text);
    x + LABEL_COLUMN_WIDTH
}

pub(super) fn entry_dimensions(node: &UiNode) -> (usize, usize, usize) {
    let requested_width = dimension_px(&node.props().common.width);
    let requested_height = dimension_px(&node.props().common.height);
    let width = if requested_width > 0 {
        requested_width
    } else {
        INPUT_WIDTH
    };
    let control_height = if requested_height > 0 {
        requested_height
    } else {
        CONTROL_HEIGHT
    };
    let row_height = if requested_height > 0 {
        requested_height
    } else {
        TEXT_HEIGHT
    };
    (width, control_height, row_height)
}

#[cfg(test)]
#[path = "ui_tree_canvas_entry/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_entry/draw_entry_value.rs"]
mod draw_entry_value;
#[cfg(test)]
use draw_entry_value::entry_value;
