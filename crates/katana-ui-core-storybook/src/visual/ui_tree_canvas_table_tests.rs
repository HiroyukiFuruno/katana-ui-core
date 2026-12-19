use super::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};

use crate::test_assert::KucTestExpect;

use crate::visual::ui_tree_canvas_palette::UiTreeCanvasPalette;

use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiTextProps};

use katana_ui_core::theme::{ColorToken, ThemeSnapshot};

const TABLE_ROW_BACKGROUND: u32 = 0xffffff;

const TABLE_HEADER_BACKGROUND: u32 = 0xeaf5ff;

const TABLE_EVEN_ROW_BACKGROUND: u32 = 0xf7fbff;

const TABLE_BORDER: u32 = 0xd0d7de;

const RED_SHIFT: u32 = 16;

const GREEN_SHIFT: u32 = 8;

const CHANNEL_MASK: u32 = 0xff;

const OPAQUE_ALPHA: u8 = 0xff;

fn color_token(name: &str, rgb: u32) -> ColorToken {
    ColorToken {
        name: name.to_string(),
        rgba: [
            ((rgb >> RED_SHIFT) & CHANNEL_MASK) as u8,
            ((rgb >> GREEN_SHIFT) & CHANNEL_MASK) as u8,
            (rgb & CHANNEL_MASK) as u8,
            OPAQUE_ALPHA,
        ],
    }
}

fn text_pixels_between_x(canvas: &Canvas, color: u32, minimum_x: usize, maximum_x: usize) -> usize {
    canvas
        .pixels()
        .iter()
        .enumerate()
        .filter(|(index, pixel)| {
            let x = index % canvas.width();
            **pixel == color && x >= minimum_x && x <= maximum_x
        })
        .count()
}

fn rows_with_color(canvas: &Canvas, expected: u32) -> Vec<usize> {
    let width = canvas.width();
    (0..canvas.height())
        .filter(|row| {
            canvas
                .pixels()
                .iter()
                .skip(row.saturating_mul(width))
                .take(width)
                .any(|pixel| *pixel == expected)
        })
        .collect()
}

fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> Option<u32> {
    canvas
        .pixels()
        .get(y.saturating_mul(canvas.width()) + x)
        .copied()
}

#[path = "ui_tree_canvas_table_tests/table_text_role.rs"]
mod table_text_role;
