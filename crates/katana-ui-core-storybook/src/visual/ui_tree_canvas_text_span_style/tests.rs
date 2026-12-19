const DOCUMENT_FONT_SIZE: f32 = 14.0;
const DOCUMENT_LINE_HEIGHT: usize = 23;
const UNDERLINE_OFFSET: usize = 17;
const STRIKETHROUGH_OFFSET: usize = 10;
use super::{draw_span_background, inline_code_height, inline_code_y_offset};
use crate::visual::canvas::Canvas;
use crate::visual::ui_tree_canvas_palette::UiTreeCanvasPalette;
use crate::visual::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use katana_ui_core::render_model::UiTextSpanStyle;
use katana_ui_core::theme::{ColorToken, ThemeSnapshot};

#[test]
fn inline_code_background_matches_export_surface_padding_and_height() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::light());
    let metrics = metrics_for_test();
    let mut canvas = Canvas::new(80, 40, palette.background);

    draw_span_background(
        &mut canvas,
        20,
        10,
        24,
        UiTextSpanStyle {
            inline_code: true,
            ..UiTextSpanStyle::default()
        },
        palette,
        metrics,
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
        8,
        20,
        UiTextSpanStyle {
            current_highlight: true,
            highlight: true,
            inline_code: true,
            ..UiTextSpanStyle::default()
        },
        palette,
        metrics,
    );
    assert_eq!(
        Some(super::CURRENT_HIGHLIGHT_BACKGROUND),
        pixel_at(&canvas, 10, 8)
    );

    draw_span_background(
        &mut canvas,
        40,
        8,
        20,
        UiTextSpanStyle {
            highlight: true,
            inline_code: true,
            ..UiTextSpanStyle::default()
        },
        palette,
        metrics,
    );
    assert_eq!(
        Some(palette.text_highlight_background),
        pixel_at(&canvas, 40, 8)
    );
}

#[test]
fn text_highlight_theme_token_blends_its_rgba_over_light_and_dark_canvas_pixels() {
    for (mut theme, background, expected_alpha_60) in [
        (ThemeSnapshot::light(), 0xe0e8f0, 0xad_b6_be),
        (ThemeSnapshot::dark(), 0x102030, 0x0e_1d_2b),
    ] {
        let fallback = UiTreeCanvasPalette::from_theme(&theme);
        assert_eq!(0x4a4620, fallback.text_highlight_background);
        let metrics = metrics_for_test();
        for (alpha, expected) in [(0, background), (60, expected_alpha_60), (255, 0x0a141e)] {
            theme
                .colors
                .retain(|token| token.name != "text-highlight-background");
            theme.colors.push(ColorToken {
                name: "text-highlight-background".to_owned(),
                rgba: [10, 20, 30, alpha],
            });
            let palette = UiTreeCanvasPalette::from_theme(&theme);
            assert_eq!(0x0a141e, palette.text_highlight_background);
            assert_eq!(alpha, palette.text_highlight_alpha);
            let mut canvas = Canvas::new(24, 32, background);
            draw_span_background(
                &mut canvas,
                0,
                0,
                20,
                UiTextSpanStyle {
                    highlight: true,
                    ..UiTextSpanStyle::default()
                },
                palette,
                metrics,
            );
            assert_eq!(expected, canvas.pixels()[0]);
            assert_eq!(background, canvas.pixels()[23]);
        }
    }
}

fn metrics_for_test() -> UiTreeTextMetrics {
    UiTreeTextMetrics {
        font_size: DOCUMENT_FONT_SIZE,
        line_height: DOCUMENT_LINE_HEIGHT,
        top_margin: 0,
        background_height: DOCUMENT_LINE_HEIGHT,
        highlight_height: DOCUMENT_LINE_HEIGHT,
        underline_offset: UNDERLINE_OFFSET,
        strikethrough_offset: STRIKETHROUGH_OFFSET,
        raster_vertical_scale: 1.0,
    }
}

fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> Option<u32> {
    canvas
        .pixels()
        .get(y.checked_mul(canvas.width())?.checked_add(x)?)
        .copied()
}
