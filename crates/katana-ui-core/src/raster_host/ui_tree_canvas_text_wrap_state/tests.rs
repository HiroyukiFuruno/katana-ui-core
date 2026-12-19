use super::*;

use crate::raster_host::text::TextRenderer;

use katana_ui_core::atom::Text;

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::render_model::UiNode;

#[test]
fn span_segments_preserve_word_spacing_newlines_and_trailing_space() {
    let span = UiTextSpan::plain(" alpha  beta\n gamma ");
    let segments = span_segments(&span);
    let text = segments
        .iter()
        .map(|segment| segment.text.as_str())
        .collect::<Vec<_>>();

    assert_eq!(text, vec![" alpha", "  beta", "\n", " gamma", " "]);
    assert!(span_segments(&UiTextSpan::plain("")).is_empty());
}

#[test]
fn span_segments_preserve_all_paragraph_separators_at_utf8_boundaries() {
    let span = UiTextSpan::plain("a\u{2029}b\rc\r\nd");
    let segments = span_segments(&span);

    assert_eq!(
        segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect::<Vec<_>>(),
        vec!["a", "\u{2029}", "b", "\r", "c", "\r\n", "d"]
    );
}

#[test]
fn wrap_state_does_not_merge_nonadjacent_cr_and_lf() {
    let (text, code, metrics) = text_context();
    let renderers = SpanTextRenderers::new(&text, &code);

    for spans in [
        vec![UiTextSpan::plain("a\r \nb")],
        vec![UiTextSpan::plain("a\r"), UiTextSpan::plain(" \nb")],
    ] {
        let mut state = SpanWrapState::new(1_000, false);
        state.push_spans(renderers, &spans, metrics);
        let lines = state.finish_with_metadata();

        assert_eq!(
            lines
                .iter()
                .map(|line| {
                    line.content
                        .iter()
                        .map(|segment| segment.text.as_str())
                        .collect::<String>()
                })
                .collect::<Vec<_>>(),
            vec!["a", "", "b"]
        );
        assert_eq!(
            lines
                .iter()
                .map(|line| line.separator_before.as_str())
                .collect::<Vec<_>>(),
            vec!["", "\r", "\n"]
        );
    }
}

#[test]
fn wrap_state_preserves_whitespace_and_wraps_between_segments() {
    let (text, code, metrics) = text_context();
    let renderers = SpanTextRenderers::new(&text, &code);
    let mut state = SpanWrapState::new(30, true);

    state.push(renderers, UiTextSpan::plain("  "), metrics);
    state.push(renderers, UiTextSpan::plain("abc"), metrics);
    state.push(renderers, UiTextSpan::plain("def"), metrics);
    let lines = state.finish();

    assert!(lines.len() >= 2);
    assert_eq!(lines[0][0].text, "  ");

    let mut empty_chunk = String::new();
    let mut direct = SpanWrapState::new(30, false);
    direct.push_current_chunk(
        &UiTextSpan::plain("x"),
        &mut empty_chunk,
        renderers,
        metrics,
    );
    assert_eq!(direct.finish(), vec![Vec::new()]);
}

#[path = "tests/state_wrap_empty.rs"]
mod state_wrap_empty;
use state_wrap_empty::text_context;
