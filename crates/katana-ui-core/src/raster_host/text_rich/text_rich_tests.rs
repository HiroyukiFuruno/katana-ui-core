use super::*;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::text_raster::{
    PlatformTextFaceSelection, PlatformTextGraphemeBounds, PlatformTextRasterConfig,
};
use katana_ui_core::theme::ThemeSnapshot;
use std::path::PathBuf;

fn renderer_without_color_emoji() -> TextRenderer {
    let config = PlatformTextRasterConfig {
        emoji_candidates: vec![PathBuf::from("/kuc-test-font-catalog/missing-emoji.ttf")],
        emoji_candidate_sha256: Vec::new(),
        ..PlatformTextRasterConfig::default()
    };
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    TextRenderer::load_with_text_raster_config(
        &facade,
        "body",
        config,
        PlatformTextFaceSelection::System,
    )
}

#[test]
fn bidi_measurement_falls_back_when_color_emoji_rasterization_is_unavailable() {
    let renderer = renderer_without_color_emoji();
    let style = RichTextStyle::new(14.0, 0xffffff).emoji(true);
    let context = RichTextBidiContext::default();

    assert_eq!(
        renderer.measure_width_rich("🔥", style),
        renderer.measure_width_rich_with_bidi_context("🔥", style, &context),
    );
}

#[test]
fn rich_layout_exercises_raster_and_fallback_paths() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let renderer = TextRenderer::load(&facade, "body");
    let style = RichTextStyle::new(14.0, 0xffffff);
    let spans = vec![RichTextLineSpan {
        text: "body".to_owned(),
        style,
    }];
    let context = RichTextBidiContext::default();

    let (layout, width) =
        renderer.measure_rich_span_layout_with_bidi_context(&spans, Some(&context), false);
    assert_eq!(1, layout.len());
    assert!(width > 0);
    assert!(renderer.measure_width_rich_with_bidi_context("body", style, &context) > 0);

    let mut canvas = Canvas::new(96, 32, 0);
    renderer.draw_rich_line_signed(&mut canvas, &spans, 0, 0);
    assert!(!canvas.text_runs().is_empty());

    let fallback_renderer = renderer_without_color_emoji();
    let fallback_spans = vec![RichTextLineSpan {
        text: "🔥".to_owned(),
        style: style.emoji(true),
    }];
    let (fallback_layout, fallback_width) =
        fallback_renderer.measure_rich_span_layout_with_bidi_context(&fallback_spans, None, false);
    assert_eq!(1, fallback_layout.len());
    assert!(fallback_width > 0);
}

#[test]
fn combined_grapheme_sidecar_partitions_selection_geometry() {
    let style = RichTextStyle::new(14.0, 0);
    let spans = vec![
        RichTextLineSpan {
            text: "e".to_owned(),
            style,
        },
        RichTextLineSpan {
            text: "\u{0301}".to_owned(),
            style,
        },
    ];
    let bounds = vec![grapheme_bounds(0, 3, 10.0, 10.0)];

    let layout = source_span_layout(&spans, &bounds, 0, false);

    assert_eq!(vec![(10, 3), (13, 7)], layout);
    assert_eq!(20, layout[1].0 + layout[1].1);
}

#[test]
fn zwj_sidecar_partitions_rtl_selection_geometry() {
    let style = RichTextStyle::new(14.0, 0);
    let spans = vec![
        RichTextLineSpan {
            text: "\u{1f469}".to_owned(),
            style,
        },
        RichTextLineSpan {
            text: "\u{200d}".to_owned(),
            style,
        },
        RichTextLineSpan {
            text: "\u{1f4bb}".to_owned(),
            style,
        },
    ];
    let bounds = vec![grapheme_bounds(0, 11, 40.0, 11.0)];

    let layout = source_span_layout(&spans, &bounds, 0, true);

    assert_eq!(vec![(47, 4), (44, 3), (40, 4)], layout);
}

#[test]
fn one_pixel_combined_grapheme_assigns_only_one_ltr_fragment() {
    let layout = source_span_layout(
        &combined_grapheme_spans(),
        &[grapheme_bounds(0, 3, 10.0, 1.0)],
        0,
        false,
    );

    assert_eq!(vec![(10, 0), (10, 1)], layout);
    assert_eq!(1, layout.iter().filter(|(_, width)| *width > 0).count());
}

#[test]
fn one_pixel_combined_grapheme_assigns_only_one_rtl_fragment() {
    let layout = source_span_layout(
        &combined_grapheme_spans(),
        &[grapheme_bounds(0, 3, 10.0, 1.0)],
        0,
        true,
    );

    assert_eq!(vec![(11, 0), (10, 1)], layout);
    assert_eq!(1, layout.iter().filter(|(_, width)| *width > 0).count());
}

#[test]
fn adjacent_arabic_bounds_keep_their_independently_rounded_raster_geometry() {
    let style = RichTextStyle::new(14.0, 0);
    let spans = vec![
        RichTextLineSpan {
            text: "\u{0633}".to_owned(),
            style,
        },
        RichTextLineSpan {
            text: "\u{0644}".to_owned(),
            style,
        },
    ];
    let bounds = vec![
        grapheme_bounds(0, 2, 10.1, 1.0),
        grapheme_bounds(2, 4, 10.9, 1.0),
    ];

    let layout = source_span_layout(&spans, &bounds, 0, true);

    assert_eq!(vec![(11, 1), (11, 1)], layout);
}

fn combined_grapheme_spans() -> Vec<RichTextLineSpan> {
    let style = RichTextStyle::new(FONT_SIZE, 0);
    vec![
        RichTextLineSpan {
            text: "e".to_owned(),
            style,
        },
        RichTextLineSpan {
            text: "\u{0301}".to_owned(),
            style,
        },
    ]
}

fn grapheme_bounds(
    byte_start: usize,
    byte_end: usize,
    x: f32,
    width: f32,
) -> PlatformTextGraphemeBounds {
    PlatformTextGraphemeBounds {
        byte_start,
        byte_end,
        x,
        y: 0.0,
        width,
        height: 1.0,
    }
}

const FONT_SIZE: f32 = 14.0;
