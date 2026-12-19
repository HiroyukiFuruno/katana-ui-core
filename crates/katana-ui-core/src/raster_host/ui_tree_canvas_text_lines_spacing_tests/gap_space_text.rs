use super::*;

#[test]
fn split_text_spans_preserve_visible_space_gap() -> Result<(), String> {
    let facade = UiCoreFacade::new(ThemeSnapshot::light());
    let renderer = TextRenderer::load(&facade, "body");
    let node = split_space_node();
    let metrics = UiTreeTextMetrics::for_node(&node);
    let mut canvas = Canvas::new(360, 96, 0xffffff);
    let area = UiTreeRenderArea {
        x: 24,
        y: 0,
        width: 300,
        height: 96,
        scroll_y: 0.0,
    };

    UiTreeTextLines::draw_spans(
        &mut canvas,
        UiTreeTextLineContext {
            renderer: &renderer,
            code_renderer: &renderer,
            node: &node,
            area,
            palette: crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette::from_theme(
                &ThemeSnapshot::light(),
            ),
            metrics,
        },
        area.x,
        20,
    );

    let gap = widest_empty_column_run_between_ink(&canvas, 0xffffff)
        .ok_or_else(|| "split span text should render ink".to_string())?;
    assert!(
        gap >= 3,
        "space between split spans must produce a visible gap, got {gap}px"
    );
    Ok(())
}

#[test]
fn single_text_span_preserves_document_space_gap() -> Result<(), String> {
    let facade = UiCoreFacade::new(ThemeSnapshot::light());
    let renderer = TextRenderer::load(&facade, "body");
    let node = single_space_node();
    let metrics = UiTreeTextMetrics::for_node(&node);
    let mut canvas = Canvas::new(360, 96, 0xffffff);
    let area = UiTreeRenderArea {
        x: 24,
        y: 0,
        width: 300,
        height: 96,
        scroll_y: 0.0,
    };

    UiTreeTextLines::draw_spans(
        &mut canvas,
        UiTreeTextLineContext {
            renderer: &renderer,
            code_renderer: &renderer,
            node: &node,
            area,
            palette: crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette::from_theme(
                &ThemeSnapshot::light(),
            ),
            metrics,
        },
        area.x,
        20,
    );

    let gap = widest_empty_column_run_between_ink(&canvas, 0xffffff)
        .ok_or_else(|| "single span text should render ink".to_string())?;
    assert!(
        gap >= whitespace_width(metrics, false),
        "space inside one span must use document whitespace width, got {gap}px"
    );
    Ok(())
}

#[test]
fn emoji_span_draws_os_color_pixels() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let renderer = TextRenderer::load(&facade, "body");
    let node = emoji_node();
    let metrics = UiTreeTextMetrics::for_node(&node);
    let mut canvas = Canvas::new(160, 96, TEST_BACKGROUND);
    let area = UiTreeRenderArea {
        x: 24,
        y: 0,
        width: 112,
        height: 96,
        scroll_y: 0.0,
    };

    UiTreeTextLines::draw_spans(
        &mut canvas,
        UiTreeTextLineContext {
            renderer: &renderer,
            code_renderer: &renderer,
            node: &node,
            area,
            palette: crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette::from_theme(
                &ThemeSnapshot::dark(),
            ),
            metrics,
        },
        area.x,
        20,
    );

    assert!(chromatic_pixel_count(&canvas) > 32);
}
