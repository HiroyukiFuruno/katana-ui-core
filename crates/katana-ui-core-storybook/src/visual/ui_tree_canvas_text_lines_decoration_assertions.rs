use super::*;

pub(super) fn assert_html_right_link_bounds(
    canvas: &Canvas,
    underline_y: usize,
    link_color: u32,
    area: UiTreeRenderArea,
    span_width: usize,
    min_x: usize,
    max_x: usize,
    metrics: UiTreeTextMetrics,
    node: &UiNode,
) {
    assert!(
        row_color_count(canvas, underline_y + 1, link_color) <= 1,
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
