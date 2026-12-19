use super::*;

#[test]
fn text_renderer_uses_antialiased_edges_for_common_draw_paths() {
    let facade = UiCoreFacade::default();
    let body_renderer = TextRenderer::load(&facade, "body");
    let code_renderer = TextRenderer::load(&facade, "code");

    assert!(
        antialias_pixels_for_draw(&body_renderer, "Body text", 16.0) > 0,
        "body draw path should contain blended glyph edge pixels"
    );
    assert!(
        antialias_pixels_for_draw(&code_renderer, "count 0", SMALL_CODE_TEXT_SIZE) > 0,
        "code draw path should contain blended glyph edge pixels"
    );
    assert!(
        antialias_pixels_for_centered_draw(&body_renderer, "Centered UI", WIDGET_LABEL_TEXT_SIZE)
            > 0,
        "centered draw path should contain blended glyph edge pixels"
    );
}

#[test]
fn presented_hidpi_text_keeps_edge_intensity_close_to_direct_text() {
    const HI_DPI_BACKGROUND: u32 = 0x1e1e1e;
    const HI_DPI_TEXT: u32 = 0xd4d4d4;
    let facade = UiCoreFacade::default();
    let renderer = TextRenderer::load(&facade, "body");
    let mut direct = Canvas::new(CANVAS_WIDTH, CANVAS_HEIGHT, HI_DPI_BACKGROUND);
    let mut scaled = Canvas::new_scaled(CANVAS_WIDTH, CANVAS_HEIGHT, 2.0, HI_DPI_BACKGROUND);

    renderer.draw(
        &mut direct,
        "KatanA Rendering Regression Test",
        TEXT_X,
        TEXT_Y,
        TEXT_SIZE,
        HI_DPI_TEXT,
    );
    renderer.draw(
        &mut scaled,
        "KatanA Rendering Regression Test",
        TEXT_X,
        TEXT_Y,
        TEXT_SIZE,
        HI_DPI_TEXT,
    );

    let presented = StorybookPresentation::present_frame_for_window(
        &scaled,
        CANVAS_WIDTH,
        CANVAS_HEIGHT,
        HI_DPI_BACKGROUND,
    );
    let direct_edge_alpha =
        average_alpha_for_antialias_pixels(&direct, HI_DPI_BACKGROUND, HI_DPI_TEXT);
    let presented_edge_alpha =
        average_alpha_for_antialias_pixels(&presented, HI_DPI_BACKGROUND, HI_DPI_TEXT);

    assert!(
        presented_edge_alpha >= direct_edge_alpha * 0.92,
        "presented HiDPI text must not crush glyph edge intensity: presented={presented_edge_alpha:.2} direct={direct_edge_alpha:.2}"
    );
}

#[test]
fn text_raster_cache_keeps_scale_separated_entries_for_hidpi_and_standard_layout() {
    let facade = UiCoreFacade::default();
    let renderer = TextRenderer::load(&facade, "body");
    let mut logical = Canvas::new(CANVAS_WIDTH, CANVAS_HEIGHT, BACKGROUND);
    let mut scaled = Canvas::new_scaled(CANVAS_WIDTH, CANVAS_HEIGHT, 2.0, BACKGROUND);

    renderer.draw(
        &mut logical,
        "cache check",
        TEXT_X,
        TEXT_Y,
        WIDGET_LABEL_TEXT_SIZE,
        TEXT,
    );
    renderer.draw(
        &mut scaled,
        "cache check",
        TEXT_X,
        TEXT_Y,
        WIDGET_LABEL_TEXT_SIZE,
        TEXT,
    );

    assert_eq!(
        2,
        renderer.cache_stats().raster_misses,
        "scale factor should split runtime raster cache entries"
    );
    assert_eq!(2, renderer.cache_stats().raster_misses);
}

#[test]
fn text_renderer_reuses_raster_cache_for_repeated_draws() {
    let facade = UiCoreFacade::default();
    let renderer = TextRenderer::load(&facade, "body");
    let mut canvas = Canvas::new(CANVAS_WIDTH, CANVAS_HEIGHT, BACKGROUND);

    renderer.draw_centered(
        &mut canvas,
        "Foundation",
        TEXT_X,
        super::super::text::TextVerticalBox::new(TEXT_Y, WIDGET_LABEL_BOX_HEIGHT),
        WIDGET_LABEL_TEXT_SIZE,
        TEXT,
    );
    let after_first = renderer.cache_stats();
    renderer.draw_centered(
        &mut canvas,
        "Foundation",
        TEXT_X + 80,
        super::super::text::TextVerticalBox::new(TEXT_Y, WIDGET_LABEL_BOX_HEIGHT),
        WIDGET_LABEL_TEXT_SIZE,
        TEXT,
    );
    let after_second = renderer.cache_stats();

    assert_eq!(1, after_first.raster_misses);
    assert_eq!(after_first, after_second);
}
