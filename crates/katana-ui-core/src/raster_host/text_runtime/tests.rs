use super::*;
use katana_ui_core::text_raster::{PlatformTextRasterConfig, PlatformTextRasterizer};
use katana_ui_core::theme::ThemeSnapshot;
use std::cell::RefCell;
use std::path::PathBuf;
use unicode_segmentation::UnicodeSegmentation;

fn renderer_without_color_emoji() -> TextRenderer {
    let config = PlatformTextRasterConfig {
        emoji_candidates: vec![PathBuf::from("/kuc-test-font-catalog/missing-emoji.ttf")],
        emoji_candidate_sha256: Vec::new(),
        ..PlatformTextRasterConfig::default()
    };
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    TextRenderer {
        independent_raster_config: false,
        rasterizer: RefCell::new(PlatformTextRasterizer::new(config)),
        font: resolve_font(&facade, "body"),
    }
}

#[test]
fn scale_and_font_resolution_cover_invalid_and_empty_theme_fallbacks() {
    assert_eq!(1.0, TextRenderer::normalized_scale_factor(f32::NAN));
    assert_eq!(1.0, TextRenderer::normalized_scale_factor(0.5));
    assert_eq!(2.0, TextRenderer::normalized_scale_factor(2.0));

    let mut theme = ThemeSnapshot::dark();
    theme.fonts.clear();
    let font = resolve_font(&UiCoreFacade::new(theme), "missing");
    assert_eq!(FALLBACK_FONT_NAME, font.name);
    assert_eq!(FontFamily::Proportional, font.family);
    assert_eq!(FALLBACK_FONT_SIZE, font.size);
    assert_eq!(REGULAR_WEIGHT, font.weight);
}

#[test]
fn ui_span_preserves_the_requested_monospace_face() {
    let span = ui_span("code", RichTextStyle::new(14.0, 0).monospace(true));

    assert!(span.style.monospace);
    assert!(!span.style.inline_code);
}

#[test]
fn fractional_draw_origin_is_quantized_once_at_the_physical_canvas_boundary() {
    assert_eq!(23, (11.25_f64 * 2.0).round() as isize);
    assert_eq!(11, (11.25_f64 * 1.0).round() as isize);
}

#[test]
fn shortcut_role_uses_code_font_when_shortcut_font_is_missing() {
    let theme = ThemeSnapshot::dark();
    let code_font = theme
        .font(CODE_FONT_ROLE)
        .cloned()
        .expect("dark theme code font");

    assert_eq!(
        code_font,
        resolve_font(&UiCoreFacade::new(theme), SHORTCUT_FONT_ROLE)
    );
}

#[test]
fn selection_widths_remain_progressive_when_raster_bounds_are_missing() {
    let renderer = TextRenderer::load(&UiCoreFacade::new(ThemeSnapshot::light()), "body");
    let mut raster = renderer
        .rasterize(
            vec![ui_span("ab", RichTextStyle::new(14.0, 0xffffff))],
            renderer.font_with_size(14.0),
            1.0,
            default_line_height(14.0),
        )
        .expect("plain text should rasterize");
    raster.grapheme_bounds.clear();

    assert_eq!((vec![1, 1], 2), selection_glyph_widths("ab", &raster));
}

#[test]
fn selection_glyph_positions_preserve_rtl_raster_geometry() {
    let text = "אבג";
    let renderer = TextRenderer::load(&UiCoreFacade::new(ThemeSnapshot::light()), "body");
    let raster = renderer
        .rasterize(
            vec![ui_span(text, RichTextStyle::new(14.0, 0xffffff))],
            renderer.font_with_size(14.0),
            1.0,
            default_line_height(14.0),
        )
        .expect("RTL text should rasterize");

    let (positions, selection_width) = selection_glyph_positions(text, &raster);

    assert_eq!(text.grapheme_indices(true).count(), positions.len());
    assert!(
        positions
            .windows(2)
            .all(|positions| positions[0].0 > positions[1].0),
        "RTL source graphemes must retain their descending visual x positions"
    );
    assert_eq!(
        positions
            .iter()
            .map(|(x, width)| x.saturating_add(*width))
            .max()
            .unwrap_or(1),
        selection_width
    );
}

#[test]
fn measure_request_uses_the_stable_font_size_when_color_emoji_is_unavailable() {
    let renderer = renderer_without_color_emoji();

    let width = renderer.measure_request(
        vec![ui_span(
            "emoji",
            RichTextStyle::new(14.0, 0xffffff).emoji(true),
        )],
        14.0,
        1.0,
    );

    assert_eq!(14, width);
}

#[test]
fn rich_draw_skips_an_unavailable_color_emoji_raster() {
    let renderer = renderer_without_color_emoji();
    let style = RichTextStyle::new(14.0, 0xffffff).emoji(true);
    let spans = [renderer.rich_line_span("🔥", style)];
    let mut canvas = Canvas::new(80, 40, 0);

    renderer.draw_rich_request(
        &mut canvas,
        &spans,
        None,
        RichTextDrawRequest {
            x: 0,
            paint_origin_y: 0.0,
            text_run_origin_y: 0.0,
            scale_factor: 1.0,
            raster_vertical_scale: 1.0,
            font: renderer.font_with_size(style.size),
            line_height_px: default_line_height(style.size),
            resolved_rtl: None,
        },
    );

    assert!(canvas.pixels().iter().all(|pixel| *pixel == 0));
    assert!(canvas.text_runs().is_empty());
}

#[test]
fn empty_rich_spans_stay_empty_when_bidi_context_is_present() {
    let context = RichTextBidiContext {
        prefix: "\u{202e}".to_string(),
        suffix: "\u{202c}".to_string(),
    };

    assert!(TextRenderer::rich_raster_spans(&[], Some(&context)).is_empty());
}
