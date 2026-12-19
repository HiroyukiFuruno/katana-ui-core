use super::canvas::Canvas;

use super::presentation::StorybookPresentation;

use super::text::TextRenderer;

use super::text_test_support::{
    BACKGROUND, CANVAS_HEIGHT, CANVAS_WIDTH, SMALL_CODE_TEXT_SIZE, TEXT, TEXT_SIZE, TEXT_X, TEXT_Y,
    WIDGET_LABEL_BOX_HEIGHT, WIDGET_LABEL_TEXT_SIZE, antialias_intensity_levels_count,
    antialias_pixel_count_for_colors, antialias_pixels_for_centered_draw,
    antialias_pixels_for_draw, average_alpha_for_antialias_pixels, scale_nearest,
};

use katana_ui_core::facade::UiCoreFacade;

#[test]
fn text_on_hidpi_canvas_has_more_anti_aliased_pixels_than_nearest_scaled_1x_canvas() {
    const HI_DPI_BACKGROUND: u32 = 0x000000;
    const HI_DPI_TEXT: u32 = 0xffffff;
    let facade = UiCoreFacade::default();
    let renderer = TextRenderer::load(&facade, "body");
    let mut logical = Canvas::new(CANVAS_WIDTH, CANVAS_HEIGHT, HI_DPI_BACKGROUND);
    let mut scaled = Canvas::new_scaled(CANVAS_WIDTH, CANVAS_HEIGHT, 2.0, HI_DPI_BACKGROUND);

    renderer.draw(
        &mut logical,
        "retina",
        TEXT_X,
        TEXT_Y,
        WIDGET_LABEL_TEXT_SIZE,
        HI_DPI_TEXT,
    );
    renderer.draw(
        &mut scaled,
        "retina",
        TEXT_X,
        TEXT_Y,
        WIDGET_LABEL_TEXT_SIZE,
        HI_DPI_TEXT,
    );

    let scaled_from_logical = scale_nearest(&logical, 2);
    assert_hidpi_antialias_advantage(
        &scaled,
        &scaled_from_logical,
        HI_DPI_BACKGROUND,
        HI_DPI_TEXT,
    );
}

fn assert_hidpi_antialias_advantage(
    scaled: &Canvas,
    scaled_from_logical: &Canvas,
    background: u32,
    text: u32,
) {
    let antialias_hidpi = antialias_pixel_count_for_colors(scaled, background, text);
    let antialias_nearest = antialias_pixel_count_for_colors(scaled_from_logical, background, text);
    let avg_alpha_hidpi = average_alpha_for_antialias_pixels(scaled, background, text);
    let avg_alpha_nearest =
        average_alpha_for_antialias_pixels(scaled_from_logical, background, text);
    let differing_pixels = scaled
        .pixels()
        .iter()
        .zip(scaled_from_logical.pixels())
        .filter(|(lhs, rhs)| lhs != rhs)
        .count();

    assert!(scaled.pixels() != scaled_from_logical.pixels());
    assert!(
        antialias_hidpi > 0 && antialias_nearest > 0,
        "both render paths should produce anti-aliased pixels"
    );
    assert!(
        antialias_intensity_levels_count(scaled, background, text)
            > antialias_intensity_levels_count(scaled_from_logical, background, text,),
        "hidpi rendering should expose a finer anti-aliased intensity spread than nearest scaling"
    );
    assert_ne!(
        avg_alpha_hidpi, avg_alpha_nearest,
        "hidpi and nearest-scaled rendering should differ in antialias intensity"
    );
    assert!(
        differing_pixels > 0,
        "hidpi rendering should produce different raster than nearest-scaling 1x"
    );
}

#[path = "text_antialias_tests/text_renderer_hidpi.rs"]
mod text_renderer_hidpi;
