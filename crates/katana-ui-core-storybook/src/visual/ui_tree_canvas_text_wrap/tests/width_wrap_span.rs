use super::*;

#[test]
fn span_segments_preserve_whitespace_only_syntax_spans() {
    let span = UiTextSpan {
        text: " ".to_string(),
        style: UiTextSpanStyle::default(),
        link_target: String::new(),
    };

    let segments = span_segments(&span);

    assert_eq!(1, segments.len());
    assert_eq!(" ", segments[0].text);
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

#[test]
fn wrap_width_uses_same_whitespace_contract_as_span_drawing() {
    let theme = ThemeSnapshot::light();
    let facade = UiCoreFacade::new(theme);
    let renderer = TextRenderer::load(&facade, "body");
    let node: UiNode = Text::new("H1 Heading").text_role("body").into();
    let metrics = UiTreeTextMetrics::for_node(&node);
    let space = UiTextSpan::plain(" ");

    let width = span_width(
        SpanTextRenderers::new(&renderer, &renderer),
        &space,
        metrics,
        false,
    );

    assert_eq!(whitespace_width(metrics, false), width);
}

#[test]
fn explicit_width_controls_document_text_wrap_area() {
    let node = UiNode::new(UiNodeKind::Text, "body")
        .common(UiCommonProps::default().width(UiDimension::Px(320)));
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 1280,
        height: 120,
        scroll_y: 0.0,
    };

    let width = available_width(&node, 56, area);

    assert_eq!(320, width);
}

pub(super) fn assert_compact_inline_code_wraps_like_viewer_surface(
    font_role: &str,
    text_role: &str,
) {
    let (lines, widths) = compact_code_wrapped_lines(font_role, text_role);
    assert_compact_code_lines(&lines, &widths);
}

#[test]
fn plain_no_wrap_text_keeps_single_line_when_width_is_small() {
    let theme = ThemeSnapshot::light();
    let facade = UiCoreFacade::new(theme);
    let renderer = TextRenderer::load(&facade, "body");
    let node: UiNode = Text::new("This is a very long line that must not wrap")
        .text_role("body")
        .wrap(UiTextWrapMode::NoWrap)
        .into();
    let metrics = UiTreeTextMetrics::for_node(&node);

    let lines = UiTreeTextWrap::plain_lines(
        &renderer,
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
    assert_eq!("This is a very long line that must not wrap", lines[0]);
}

#[test]
fn plain_wrap_text_uses_available_width() {
    let theme = ThemeSnapshot::light();
    let facade = UiCoreFacade::new(theme);
    let renderer = TextRenderer::load(&facade, "body");
    let node: UiNode = Text::new("This is a very long line that must wrap")
        .text_role("body")
        .wrap(UiTextWrapMode::Wrap)
        .into();
    let metrics = UiTreeTextMetrics::for_node(&node);

    let lines = UiTreeTextWrap::plain_lines(
        &renderer,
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

    assert!(lines.len() > 1);
}
