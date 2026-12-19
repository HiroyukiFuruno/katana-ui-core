use super::*;

#[test]
fn inline_code_background_matches_export_surface_padding_and_height() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::light());
    let metrics = metrics_for_test();
    let mut canvas = Canvas::new(80, 40, palette.background);

    draw_span_background(
        &mut canvas,
        20,
        10.0,
        24,
        UiTextSpanStyle {
            inline_code: true,
            ..UiTextSpanStyle::default()
        },
        palette,
        metrics,
        0.0,
    );

    assert_eq!(1, inline_code_y_offset(metrics));
    assert_eq!(17, inline_code_height(metrics));
    assert_eq!(
        Some(palette.inline_code_background),
        pixel_at(&canvas, 16, 11)
    );
    assert_eq!(
        Some(palette.inline_code_background),
        pixel_at(&canvas, 47, 27)
    );
    assert_eq!(Some(palette.background), pixel_at(&canvas, 15, 11));
    assert_eq!(Some(palette.background), pixel_at(&canvas, 16, 28));
}

#[test]
fn highlight_backgrounds_take_priority_over_inline_code() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
    let metrics = metrics_for_test();
    let mut canvas = Canvas::new(80, 40, palette.background);

    draw_span_background(
        &mut canvas,
        10,
        8.0,
        20,
        UiTextSpanStyle {
            current_highlight: true,
            highlight: true,
            inline_code: true,
            ..UiTextSpanStyle::default()
        },
        palette,
        metrics,
        0.0,
    );
    assert_eq!(
        Some(super::super::CURRENT_HIGHLIGHT_BACKGROUND),
        pixel_at(&canvas, 10, 8)
    );

    draw_span_background(
        &mut canvas,
        40,
        8.0,
        20,
        UiTextSpanStyle {
            highlight: true,
            inline_code: true,
            ..UiTextSpanStyle::default()
        },
        palette,
        metrics,
        0.0,
    );
    assert_eq!(
        Some(palette.text_highlight_background),
        pixel_at(&canvas, 40, 8)
    );
}

#[test]
fn span_background_keeps_fractional_line_tops_until_physical_rasterization() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
    let metrics = metrics_for_test();
    let mut canvas = Canvas::new_scaled(80, 80, 2.0, palette.background);

    draw_span_background(
        &mut canvas,
        10,
        31.5,
        20,
        UiTextSpanStyle {
            highlight: true,
            ..UiTextSpanStyle::default()
        },
        palette,
        metrics,
        0.0,
    );

    assert_eq!(Some(palette.background), pixel_at(&canvas, 20, 62));
    assert_eq!(
        Some(palette.text_highlight_background),
        pixel_at(&canvas, 20, 63)
    );
}

pub(super) fn metrics_for_test() -> UiTreeTextMetrics {
    UiTreeTextMetrics {
        font_size: 14.0,
        line_height: 23,
        line_box_height: 23.0,
        top_margin: 0,
        baseline_from_line_box_top: None,
        background_height: 23,
        highlight_height: 23,
        underline_offset: 17,
        strikethrough_offset: 10,
        raster_vertical_scale: 1.0,
    }
}

pub(super) fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> Option<u32> {
    canvas
        .pixels()
        .get(y.checked_mul(canvas.width())?.checked_add(x)?)
        .copied()
}
