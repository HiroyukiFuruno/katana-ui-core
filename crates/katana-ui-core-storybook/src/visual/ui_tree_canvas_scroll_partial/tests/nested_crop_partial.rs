use super::*;

#[test]
fn fractional_scale_partial_text_matches_the_full_physical_crop_at_nonzero_phase() {
    let (renderer, palette, area) = render_context();
    let text: UiNode = Text::new("phase-aware partial text").into();
    let source_y = 0.75;
    let mut full = Canvas::new_scaled_with_logical_phase(
        area.width,
        area.height,
        1.25,
        area.x,
        area.y as f64 - f64::from(source_y),
        palette.background,
    );
    let mut full_y = 0;
    renderer.render_node(
        &mut full,
        &text,
        4,
        &mut full_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: area.width,
            height: area.height,
            scroll_y: source_y,
        },
        palette,
    );
    let mut partial = Canvas::new_scaled(96, 48, 1.25, palette.background);
    draw_partially_visible_node(
        &renderer,
        &mut partial,
        &text,
        8,
        30,
        source_y,
        area,
        palette,
    );

    let physical_dest_x = partial.to_physical_x(area.x);
    let physical_dest_y = partial.to_physical_y(area.y);
    for y in 0..full.height() {
        for x in 0..full.width() {
            assert_eq!(
                full.pixels()[y * full.width() + x],
                partial.pixels()[(physical_dest_y + y) * partial.width() + physical_dest_x + x],
                "partial text differs from the full physical crop at x={x}, y={y}"
            );
        }
    }
}

#[test]
fn nested_scroll_partial_matches_full_crop_with_destination_logical_phase() {
    let (renderer, palette, area) = render_context();
    let source_y = 0.75;
    let target_phase_x = 3_usize;
    let target_phase_y = 2.5;
    let outer = nested_scroll_node(area);
    let source = render_nested_scroll_source(
        &renderer,
        &outer,
        area,
        palette,
        source_y,
        target_phase_x,
        target_phase_y,
    );
    let expected = render_expected_nested_crop(
        &source,
        area,
        palette,
        source_y,
        target_phase_x,
        target_phase_y,
    );
    let partial = render_nested_partial_crop(
        &renderer,
        &outer,
        area,
        palette,
        source_y,
        target_phase_x,
        target_phase_y,
    );
    assert_nested_partial_matches_expected(&expected, &partial);
    assert_nested_text_run_bounds(&expected, &partial);
    assert_nested_text_selection_metadata(&expected, &partial);
}

pub(super) fn nested_scroll_node(area: UiTreeRenderArea) -> UiNode {
    let inner = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: area.width as u32,
            viewport_height: area.height as u32,
            offset_y: 1,
            ..UiScrollAreaProps::default()
        })
        .child(Text::new("nested phase-aware scroll content"));
    UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: area.width as u32,
            viewport_height: area.height as u32,
            ..UiScrollAreaProps::default()
        })
        .child(inner)
}

pub(super) fn render_nested_partial_crop(
    renderer: &UiTreeCanvasRenderer,
    outer: &UiNode,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
    source_y: f32,
    target_phase_x: usize,
    target_phase_y: f64,
) -> Canvas {
    let mut partial = Canvas::new_scaled_with_logical_phase(
        96,
        48,
        1.25,
        target_phase_x,
        target_phase_y,
        palette.background,
    );
    draw_partially_visible_node(
        renderer,
        &mut partial,
        outer,
        8,
        30,
        source_y,
        area,
        palette,
    );
    partial
}

pub(super) fn nested_text_run<'a>(
    canvas: &'a Canvas,
    description: &str,
) -> &'a crate::visual::SelectableTextRun {
    let runs: Vec<_> = canvas
        .text_runs()
        .iter()
        .filter(|run| run.text() == "nested phase-aware scroll content")
        .collect();
    assert_eq!(1, runs.len(), "{description} must expose the nested text");
    runs[0]
}
