use super::{draw_span_background, inline_code_height, inline_code_y_offset};

use crate::raster_host::canvas::Canvas;

use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;

use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

use katana_ui_core::render_model::UiTextSpanStyle;

use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn document_highlight_backgrounds_preserve_fractional_height_between_lines() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
    let mut metrics = metrics_for_test();
    metrics.line_height = 32;
    metrics.line_box_height = 31.5;
    metrics.baseline_from_line_box_top = Some(12.0);
    metrics.highlight_height = 32;
    let mut canvas = Canvas::new_scaled(80, 64, 2.0, palette.background);

    draw_span_background(
        &mut canvas,
        10,
        0.0,
        20,
        UiTextSpanStyle {
            highlight: true,
            ..UiTextSpanStyle::default()
        },
        palette,
        metrics,
        0.0,
    );
    draw_span_background(
        &mut canvas,
        10,
        31.5,
        20,
        UiTextSpanStyle {
            current_highlight: true,
            ..UiTextSpanStyle::default()
        },
        palette,
        metrics,
        0.0,
    );

    assert_eq!(
        Some(palette.text_highlight_background),
        pixel_at(&canvas, 20, 62)
    );
    assert_eq!(
        Some(super::CURRENT_HIGHLIGHT_BACKGROUND),
        pixel_at(&canvas, 20, 63)
    );
}

#[test]
fn inline_code_background_tracks_raster_baseline() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::light());
    let mut metrics = metrics_for_test();
    metrics.baseline_from_line_box_top = Some(12.0);

    let mut shifted_canvas = Canvas::new(80, 50, palette.background);
    draw_span_background(
        &mut shifted_canvas,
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
    assert_eq!(Some(palette.background), pixel_at(&shifted_canvas, 16, 20));
    assert_eq!(Some(palette.background), pixel_at(&shifted_canvas, 16, 11));
    assert_eq!(
        Some(palette.inline_code_background),
        pixel_at(&shifted_canvas, 16, 23),
    );

    let mut synced_canvas = Canvas::new(80, 50, palette.background);
    draw_span_background(
        &mut synced_canvas,
        20,
        10.0,
        24,
        UiTextSpanStyle {
            inline_code: true,
            ..UiTextSpanStyle::default()
        },
        palette,
        metrics,
        12.0,
    );
    assert_eq!(
        Some(palette.inline_code_background),
        pixel_at(&synced_canvas, 16, 11),
    );
    assert_eq!(Some(palette.background), pixel_at(&synced_canvas, 16, 29));
}

#[path = "tests/background_code_inline.rs"]
mod background_code_inline;
use background_code_inline::{metrics_for_test, pixel_at};
