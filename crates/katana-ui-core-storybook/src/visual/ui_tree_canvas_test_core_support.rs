use super::*;

pub(in crate::visual) fn foreground_pixels_in_rows(
    canvas: &Canvas,
    palette: UiTreeCanvasPalette,
    start_y: usize,
    end_y: usize,
) -> usize {
    let start = start_y.min(canvas.height()).saturating_mul(canvas.width());
    let end = end_y
        .min(canvas.height())
        .saturating_mul(canvas.width())
        .min(canvas.pixels().len());
    canvas.pixels()[start..end]
        .iter()
        .filter(|pixel| {
            **pixel != palette.background
                && **pixel != palette.code_background
                && **pixel != palette.muted_border
        })
        .count()
}

pub(in crate::visual) fn color_pixels_between_x(
    canvas: &Canvas,
    expected: u32,
    minimum_x: usize,
    maximum_x: usize,
) -> usize {
    canvas
        .pixels()
        .iter()
        .enumerate()
        .filter(|(index, pixel)| {
            let x = index % canvas.width();
            **pixel == expected && x >= minimum_x && x <= maximum_x
        })
        .count()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) struct VerticalBounds {
    pub(in crate::visual) top: usize,
    pub(in crate::visual) bottom: usize,
}

impl VerticalBounds {
    pub(in crate::visual) const fn center_twice(self) -> usize {
        self.top + self.bottom
    }
}

pub(in crate::visual) fn first_content_x(canvas: &Canvas) -> Option<usize> {
    let background = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark()).background;
    canvas
        .pixels()
        .iter()
        .position(|pixel| *pixel != background)
        .map(|index| index % canvas.width())
}

pub(in crate::visual) fn leftmost_content_x(canvas: &Canvas, background: u32) -> Option<usize> {
    canvas
        .pixels()
        .iter()
        .enumerate()
        .filter(|(_, pixel)| **pixel != background)
        .map(|(index, _)| index % canvas.width())
        .min()
}

pub(in crate::visual) fn first_row_for_non_background(
    canvas: &Canvas,
    background: u32,
) -> Option<usize> {
    canvas
        .pixels()
        .iter()
        .position(|pixel| *pixel != background)
        .map(|index| index / canvas.width())
}

pub(in crate::visual) fn first_row_containing_color_after(
    canvas: &Canvas,
    color: u32,
    minimum_y: usize,
) -> Option<usize> {
    let start = minimum_y.saturating_mul(canvas.width());
    canvas
        .pixels()
        .iter()
        .enumerate()
        .skip(start)
        .find(|(_, pixel)| **pixel == color)
        .map(|(index, _)| index / canvas.width())
}

#[cfg(test)]
mod tests {
    use super::{Canvas, first_row_content_x_after, first_row_for_color};

    #[test]
    fn color_search_helpers_return_none_when_the_color_is_absent() {
        let canvas = Canvas::new(2, 2, 0);

        assert_eq!(None, first_row_for_color(&canvas, 1));
        assert_eq!(None, first_row_content_x_after(&canvas, 1, 0));
    }
}

#[path = "ui_tree_canvas_test_core_support/tree_nodes_canvas.rs"]
mod tree_nodes_canvas;
pub(in crate::visual) use tree_nodes_canvas::{
    context_menu_node_for_test, count_pixel, first_row_content_x_after, first_row_for_color,
    hovered_interaction, left_pane_like_tree_canvas_root, nested_tree_nodes, pixel_at,
    render_canvas, rightmost_content_x, settings_list_root, tree_nodes_for_test,
};
