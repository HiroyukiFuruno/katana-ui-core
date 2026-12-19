use super::{
    MAX_PLAIN_LINE_CACHE_ENTRIES, PLAIN_LINE_CACHE, PlainLineCacheKey, UiTreeTextWrap,
    alert_plain_lines, available_width, fixed_char_chunks, remember_plain_lines,
    span_no_wrap_lines, span_segments, span_width,
};

use crate::visual::text::TextRenderer;

use crate::visual::ui_tree_canvas_text_line_width::{SpanTextRenderers, whitespace_width};

use crate::visual::ui_tree_canvas_text_metrics::{UiTreeDocumentTypography, UiTreeTextMetrics};

use crate::visual::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::atom::Text;

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::render_model::{
    UiCommonProps, UiDimension, UiEdgeInsets, UiNode, UiNodeKind, UiTextProps, UiTextSpan,
    UiTextSpanStyle, UiTextWrapMode,
};

use katana_ui_core::theme::{FontFamily, FontToken, ThemeSnapshot};

#[test]
fn html_centered_katana_fixture_sentence_stays_on_one_line_at_preview_width() {
    let theme = ThemeSnapshot::light();
    let facade = UiCoreFacade::new(theme);
    let renderer = TextRenderer::load(&facade, "body");
    let text = "Second centered paragraph — should NOT overlap with the first one.";
    let node: UiNode = Text::new(text)
        .text_role("html-centered")
        .wrap(UiTextWrapMode::Wrap)
        .into();
    let metrics = UiTreeTextMetrics::for_node(&node);

    let lines = UiTreeTextWrap::plain_lines(
        &renderer,
        &node,
        14,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 1280,
            height: 120,
            scroll_y: 0.0,
        },
        metrics,
    );

    assert_eq!(vec![text.to_string()], lines);
}

#[test]
fn html_centered_katana_fixture_spans_stay_on_one_line_at_preview_width() {
    let theme = ThemeSnapshot::light();
    let facade = UiCoreFacade::new(theme);
    let renderer = TextRenderer::load(&facade, "body");
    let text = "Second centered paragraph — should NOT overlap with the first one.";
    let node = UiNode::new(UiNodeKind::Text, text).text(UiTextProps {
        role: "html-centered".to_string(),
        wrap: UiTextWrapMode::Wrap,
        spans: vec![UiTextSpan::plain(text)],
        ..UiTextProps::default()
    });
    let metrics = UiTreeTextMetrics::for_node(&node);

    let lines = UiTreeTextWrap::span_lines(
        SpanTextRenderers::new(&renderer, &renderer),
        &node,
        14,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 1280,
            height: 120,
            scroll_y: 0.0,
        },
        metrics,
    );

    assert_eq!(1, lines.len());
    let rendered = lines[0]
        .iter()
        .map(|span| span.text.as_str())
        .collect::<String>();
    assert_eq!(text, rendered);
}

#[test]
fn span_no_wrap_text_keeps_single_visual_line() {
    let theme = ThemeSnapshot::light();
    let facade = UiCoreFacade::new(theme);
    let renderer = TextRenderer::load(&facade, "body");
    let node = UiNode::new(UiNodeKind::Text, "link text").text(UiTextProps {
        role: "body".to_string(),
        wrap: UiTextWrapMode::NoWrap,
        spans: vec![UiTextSpan {
            text: "This is a very long linked text that must not wrap".to_string(),
            style: UiTextSpanStyle::default(),
            link_target: "https://example.com".to_string(),
        }],
        ..UiTextProps::default()
    });
    let metrics = UiTreeTextMetrics::for_node(&node);

    let lines = UiTreeTextWrap::span_lines(
        SpanTextRenderers::new(&renderer, &renderer),
        &node,
        0,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 120,
            height: 80,
            scroll_y: 0.0,
        },
        metrics,
    );

    assert_eq!(1, lines.len());
    assert_eq!(
        "This is a very long linked text that must not wrap",
        lines[0][0].text
    );
}

#[path = "tests/code_compact_lines.rs"]
mod code_compact_lines;
use code_compact_lines::{
    assert_compact_code_lines, assert_preview_sample_lines, compact_code_wrapped_lines,
};

#[path = "tests/plain_text_available.rs"]
mod plain_text_available;

#[path = "tests/width_wrap_span.rs"]
mod width_wrap_span;
use width_wrap_span::assert_compact_inline_code_wraps_like_viewer_surface;

#[path = "tests/line_preview_sample.rs"]
mod line_preview_sample;
