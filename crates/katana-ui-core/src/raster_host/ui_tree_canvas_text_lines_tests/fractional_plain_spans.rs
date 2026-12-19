use super::*;

#[test]
fn document_baseline_metrics_render_plain_and_spans_with_fractional_line_boxes() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let renderer = TextRenderer::load(&facade, "body");
    let node: UiNode = Text::new("Baseline")
        .text_role("body")
        .text_spans(vec![UiTextSpan::plain("Baseline")])
        .into();
    let mut metrics = UiTreeTextMetrics::for_node(&node);
    metrics.line_height = 32;
    metrics.line_box_height = 31.5;
    metrics.baseline_from_line_box_top = Some(18.5);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 320,
        height: 120,
        scroll_y: 0.0,
    };
    let palette = crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette::from_theme(
        &ThemeSnapshot::dark(),
    );
    let mut canvas = Canvas::new(320, 120, TEST_BACKGROUND);

    draw_fractional_plain_and_spans(&renderer, &node, area, palette, metrics, &mut canvas);

    assert!(
        canvas
            .pixels()
            .iter()
            .any(|pixel| *pixel != TEST_BACKGROUND),
        "a fractional document line box must draw plain and span text"
    );
}

pub(super) fn draw_fractional_plain_and_spans(
    renderer: &TextRenderer,
    node: &UiNode,
    area: UiTreeRenderArea,
    palette: crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette,
    metrics: UiTreeTextMetrics,
    canvas: &mut Canvas,
) {
    UiTreeTextLines::draw_plain(
        canvas,
        UiTreeTextLineContext {
            renderer,
            code_renderer: renderer,
            node,
            area,
            palette,
            metrics,
        },
        0,
        0,
        TEST_START_Y,
    );
    UiTreeTextLines::draw_spans_at_logical_y(
        canvas,
        UiTreeTextLineContext {
            renderer,
            code_renderer: renderer,
            node,
            area,
            palette,
            metrics,
        },
        0,
        TEST_SPAN_LOGICAL_Y,
    );
}

#[test]
fn fractional_logical_origin_quantizes_at_the_scaled_paint_boundary() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let renderer = TextRenderer::load(&facade, "body");
    let node: UiNode = Text::new("Current")
        .text_role("body")
        .text_spans(vec![UiTextSpan {
            text: "Current".into(),
            style: UiTextSpanStyle {
                current_highlight: true,
                ..UiTextSpanStyle::default()
            },
            link_target: String::new(),
        }])
        .into();
    let metrics = UiTreeTextMetrics::for_node(&node);
    let palette = crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette::from_theme(
        &ThemeSnapshot::dark(),
    );
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 160,
        height: 120,
        scroll_y: 0.0,
    };
    let mut canvas = Canvas::new_scaled(160, 120, 2.0, TEST_BACKGROUND);

    fractional_tests::draw_fractional_span(&mut canvas, &renderer, &node, area, palette, metrics);

    assert_eq!(
        TEST_BACKGROUND,
        canvas.pixels()[62 * canvas.width()],
        "31.5 logical px must not floor to physical row 62 at scale 2"
    );
    assert_ne!(
        TEST_BACKGROUND,
        canvas.pixels()[63 * canvas.width()],
        "31.5 logical px must quantize to physical row 63 at scale 2"
    );
}
