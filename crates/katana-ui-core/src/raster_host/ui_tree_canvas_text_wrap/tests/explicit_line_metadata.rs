use super::*;

#[test]
fn paragraph_line_metadata_preserves_consecutive_explicit_separators() {
    let lines = super::super::paragraph_lines("alpha\r\u{2029}beta");

    assert_eq!(
        lines
            .iter()
            .map(|line| line.content.as_str())
            .collect::<Vec<_>>(),
        vec!["alpha", "", "beta"]
    );
    assert_eq!(
        lines
            .iter()
            .map(|line| line.separator_before.as_str())
            .collect::<Vec<_>>(),
        vec!["", "\r", "\u{2029}"]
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
fn paragraph_line_metadata_keeps_crlf_as_one_explicit_separator() {
    let lines = super::super::paragraph_lines("alpha\r\nbeta");

    assert_eq!(
        lines
            .iter()
            .map(|line| line.content.as_str())
            .collect::<Vec<_>>(),
        vec!["alpha", "beta"]
    );
    assert_eq!(
        lines
            .iter()
            .map(|line| line.separator_before.as_str())
            .collect::<Vec<_>>(),
        vec!["", "\r\n"]
    );
    assert_eq!(
        lines
            .iter()
            .map(|line| line.separator_is_explicit)
            .collect::<Vec<_>>(),
        vec![false, true]
    );
}

#[test]
fn no_wrap_lines_merge_crlf_across_adjacent_spans() {
    let lines = super::super::paragraphs::span_no_wrap_lines_with_metadata(&[
        UiTextSpan::plain("a\r"),
        UiTextSpan::plain("\nb"),
    ]);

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

#[test]
fn no_wrap_lines_do_not_merge_nonadjacent_cr_and_lf() {
    for spans in [
        vec![UiTextSpan::plain("a\r \nb")],
        vec![UiTextSpan::plain("a\r"), UiTextSpan::plain(" \nb")],
    ] {
        let lines = super::super::paragraphs::span_no_wrap_lines_with_metadata(&spans);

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
            vec!["a", " ", "b"]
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
fn code_role_span_wrapping_preserves_leading_whitespace() {
    let theme = ThemeSnapshot::light();
    let facade = UiCoreFacade::new(theme);
    let renderer = TextRenderer::load(&facade, "code");
    let node = UiNode::new(UiNodeKind::Text, "    println")
        .font_role("code")
        .text(UiTextProps {
            role: "code".to_string(),
            spans: vec![
                UiTextSpan {
                    text: "    ".to_string(),
                    style: UiTextSpanStyle::default(),
                    link_target: String::new(),
                },
                UiTextSpan {
                    text: "println".to_string(),
                    style: UiTextSpanStyle::default(),
                    link_target: String::new(),
                },
            ],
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
            width: 400,
            height: 80,
            scroll_y: 0.0,
        },
        metrics,
    );

    assert_eq!("    ", lines[0][0].text);
    assert_eq!("println", lines[0][1].text);
}
