use super::*;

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

#[test]
fn plain_wrap_text_subtracts_right_padding_from_available_width() {
    let theme = ThemeSnapshot::light();
    let facade = UiCoreFacade::new(theme);
    let renderer = TextRenderer::load(&facade, "body");
    let text = "This line wraps more aggressively when right padding reserves controls.";
    let no_padding: UiNode = Text::new(text)
        .text_role("body")
        .wrap(UiTextWrapMode::Wrap)
        .into();
    let padded: UiNode = Text::new(text)
        .text_role("body")
        .wrap(UiTextWrapMode::Wrap)
        .common(UiCommonProps::default().padding(UiEdgeInsets {
            right: UiDimension::Px(180),
            ..UiEdgeInsets::default()
        }))
        .into();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 320,
        height: 160,
        scroll_y: 0.0,
    };

    let no_padding_lines = UiTreeTextWrap::plain_lines(
        &renderer,
        &no_padding,
        0,
        area,
        UiTreeTextMetrics::for_node(&no_padding),
    );
    let padded_lines = UiTreeTextWrap::plain_lines(
        &renderer,
        &padded,
        0,
        area,
        UiTreeTextMetrics::for_node(&padded),
    );

    assert!(padded_lines.len() > no_padding_lines.len());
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
