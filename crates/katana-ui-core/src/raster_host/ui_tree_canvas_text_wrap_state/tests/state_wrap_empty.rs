use super::*;

pub(super) fn text_context() -> (TextRenderer, TextRenderer, UiTreeTextMetrics) {
    let facade = UiCoreFacade::default();
    let text = TextRenderer::load(&facade, "body");
    let code = TextRenderer::load(&facade, "code");
    let node: UiNode = Text::new("sample").into();
    (text, code, UiTreeTextMetrics::for_node(&node))
}

#[test]
fn wrap_state_handles_empty_newline_whitespace_and_oversized_segments() {
    let (text, code, metrics) = text_context();
    let renderers = SpanTextRenderers::new(&text, &code);
    let mut state = SpanWrapState::new(12, false);

    state.start_new_line("\n", false);
    state.push(renderers, UiTextSpan::plain("   "), metrics);
    state.push(renderers, UiTextSpan::plain("a"), metrics);
    state.push(renderers, UiTextSpan::plain("\n"), metrics);
    state.push(renderers, UiTextSpan::plain("oversized"), metrics);
    let lines = state.finish();

    assert!(lines.len() > 2);
    assert_eq!(lines[0][0].text, "a");
    assert_eq!(
        lines
            .iter()
            .flatten()
            .map(|segment| segment.text.as_str())
            .collect::<String>(),
        "aoversized"
    );

    let first = UiTextSpan::plain("a");
    let first_width = span_part_width(renderers, &first, metrics, false);
    let mut wrapped_whitespace = SpanWrapState::new(first_width, false);
    wrapped_whitespace.push(renderers, first, metrics);
    wrapped_whitespace.push(renderers, UiTextSpan::plain("   "), metrics);
    assert_eq!(
        "a",
        wrapped_whitespace
            .finish()
            .into_iter()
            .flatten()
            .map(|segment| segment.text)
            .collect::<String>()
    );
}

#[test]
fn wrap_state_attaches_explicit_separators_to_the_following_logical_line() {
    let (text, code, metrics) = text_context();
    let renderers = SpanTextRenderers::new(&text, &code);
    let mut state = SpanWrapState::new(1_000, false);

    state.push(renderers, UiTextSpan::plain("a"), metrics);
    state.push(renderers, UiTextSpan::plain("\r\n"), metrics);
    state.push(renderers, UiTextSpan::plain("\u{2029}"), metrics);
    state.push(renderers, UiTextSpan::plain("b"), metrics);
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
        vec!["", "\r\n", "\u{2029}"]
    );
    assert_eq!(
        lines
            .iter()
            .map(|line| line.separator_is_explicit)
            .collect::<Vec<_>>(),
        vec![false, true, true]
    );
}

#[test]
fn wrap_state_replaces_an_empty_automatic_line_with_an_explicit_separator() {
    let (text, code, metrics) = text_context();
    let renderers = SpanTextRenderers::new(&text, &code);
    let mut state = SpanWrapState::new(12, false);

    state.push(renderers, UiTextSpan::plain("oversized"), metrics);
    state.push(renderers, UiTextSpan::plain("\r\n"), metrics);
    state.push(renderers, UiTextSpan::plain("b"), metrics);
    let lines = state.finish_with_metadata();

    assert!(lines.iter().all(|line| !line.content.is_empty()));
    assert!(!lines.is_empty(), "wrapped trailing line");
    let last_index = lines.len() - 1;
    let last = &lines[last_index];
    assert_eq!(
        last.content
            .iter()
            .map(|segment| segment.text.as_str())
            .collect::<String>(),
        "b"
    );
    assert_eq!(last.separator_before, "\r\n");
    assert!(last.separator_is_explicit);
}

#[test]
fn wrap_state_merges_crlf_across_adjacent_spans() {
    let (text, code, metrics) = text_context();
    let renderers = SpanTextRenderers::new(&text, &code);
    let mut state = SpanWrapState::new(1_000, false);
    let spans = [UiTextSpan::plain("a\r"), UiTextSpan::plain("\nb")];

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
        vec!["a", "b"]
    );
    assert_eq!(
        lines
            .iter()
            .map(|line| line.separator_before.as_str())
            .collect::<Vec<_>>(),
        vec!["", "\r\n"]
    );
}
