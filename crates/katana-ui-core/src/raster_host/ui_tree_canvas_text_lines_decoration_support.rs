use super::{
    Canvas, SpanTextRenderers, TextRenderer, UiNode, UiTreeRenderArea, UiTreeTextMetrics,
    row_color_bounds, row_color_count, span_part_width, underline_y_offset,
};
use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;
use crate::test_assert::KucTestExpect;

pub(super) fn assert_right_aligned_html_underline(
    canvas: &Canvas,
    underline_y: usize,
    palette: UiTreeCanvasPalette,
    metrics: UiTreeTextMetrics,
    area: UiTreeRenderArea,
    renderer: &TextRenderer,
    node: &UiNode,
) {
    let (min_x, max_x) = row_color_bounds(canvas, underline_y, palette.link).kuc_unwrap();
    let span_width = span_part_width(
        SpanTextRenderers::new(renderer, renderer),
        &node.props().text.spans[0],
        metrics,
        false,
    );
    assert!(
        row_color_count(canvas, underline_y + 1, palette.link) <= 1,
        "HTML link underline must stay on one row with at most platform antialias residue"
    );
    let expected_min_x = area.x + area.width - span_width;
    assert!(
        min_x >= expected_min_x && min_x <= expected_min_x + 6,
        "HTML link underline must start near the rendered right-aligned text bounds: expected={expected_min_x} actual={min_x}"
    );
    let painted_width = max_x - min_x + 1;
    assert!(
        painted_width <= span_width + 8,
        "HTML link underline must not extend to the whole label row: painted={painted_width} span={span_width}"
    );
    assert!(
        painted_width < area.width.saturating_sub(40),
        "HTML link underline must stay close to text bounds, not row bounds: painted={painted_width} row={}",
        area.width
    );
    assert_eq!(
        metrics.underline_offset,
        underline_y_offset(metrics, node),
        "HTML link underline must follow the text metric underline offset, not the row bottom"
    );
}
