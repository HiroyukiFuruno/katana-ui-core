use super::*;

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn widest_empty_column_run_between_ink(
    canvas: &Canvas,
    background: u32,
) -> Option<usize> {
    let (min_x, max_x) = horizontal_non_background_bounds(canvas, background)?;
    let mut widest = 0usize;
    let mut current = 0usize;
    for x in min_x..=max_x {
        if column_has_ink(canvas, x, background) {
            widest = widest.max(current);
            current = 0;
            continue;
        }
        current += 1;
    }
    Some(widest.max(current))
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn vertical_non_background_bounds(
    canvas: &Canvas,
    background: u32,
) -> Option<(usize, usize)> {
    let mut min_y = usize::MAX;
    let mut max_y = 0usize;
    for (index, pixel) in canvas.pixels().iter().enumerate() {
        if *pixel == background {
            continue;
        }
        let y = index / canvas.width();
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    (min_y <= max_y).then_some((min_y, max_y))
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn row_color_count(
    canvas: &Canvas,
    y: usize,
    color: u32,
) -> usize {
    let start = y * canvas.width();
    canvas.pixels()[start..start + canvas.width()]
        .iter()
        .filter(|pixel| **pixel == color)
        .count()
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn row_color_bounds(
    canvas: &Canvas,
    y: usize,
    color: u32,
) -> Option<(usize, usize)> {
    let start = y.checked_mul(canvas.width())?;
    let row = canvas
        .pixels()
        .get(start..start.checked_add(canvas.width())?)?;
    let min_x = row.iter().position(|pixel| *pixel == color)?;
    let max_x = row.iter().rposition(|pixel| *pixel == color)?;
    Some((min_x, max_x))
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn chromatic_pixel_count(
    canvas: &Canvas,
) -> usize {
    canvas
        .pixels()
        .iter()
        .filter(|pixel| **pixel != TEST_BACKGROUND)
        .filter(|pixel| is_chromatic(**pixel))
        .count()
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn is_chromatic(pixel: u32) -> bool {
    let red = (pixel >> RED_SHIFT) & CHANNEL_MASK;
    let green = (pixel >> GREEN_SHIFT) & CHANNEL_MASK;
    let blue = pixel & CHANNEL_MASK;
    red != green || green != blue
}

#[path = "ui_tree_canvas_text_lines_test_support/node_html_link.rs"]
mod node_html_link;
pub(in crate::raster_host::ui_tree_canvas_text::text_lines) use node_html_link::{
    column_has_ink, emoji_node, horizontal_ink_bounds, horizontal_non_background_bounds,
    html_padded_link_node, html_right_link_node, html_span_node, padded_link_node,
    single_space_node, split_space_node, underline_node, whitespace_strike_node,
};
