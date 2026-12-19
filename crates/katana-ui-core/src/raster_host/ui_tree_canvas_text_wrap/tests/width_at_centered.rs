use super::*;

#[test]
fn explicit_width_subtracts_left_margin_from_available_width() {
    let theme = ThemeSnapshot::light();
    let facade = UiCoreFacade::new(theme);
    let renderer = TextRenderer::load(&facade, "body");
    let text = "This line wraps when html margin-left consumes row width.";
    let no_margin: UiNode = Text::new(text)
        .text_role("html-left")
        .wrap(UiTextWrapMode::Wrap)
        .common(UiCommonProps::default().width(UiDimension::Px(320)))
        .into();
    let with_margin: UiNode = Text::new(text)
        .text_role("html-left")
        .wrap(UiTextWrapMode::Wrap)
        .common(
            UiCommonProps::default()
                .width(UiDimension::Px(320))
                .margin(UiEdgeInsets {
                    left: UiDimension::Px(180),
                    ..UiEdgeInsets::default()
                }),
        )
        .into();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 640,
        height: 160,
        scroll_y: 0.0,
    };

    let no_margin_lines = UiTreeTextWrap::plain_lines(
        &renderer,
        &no_margin,
        0,
        area,
        UiTreeTextMetrics::for_node(&no_margin),
    );
    let with_margin_lines = UiTreeTextWrap::plain_lines(
        &renderer,
        &with_margin,
        0,
        area,
        UiTreeTextMetrics::for_node(&with_margin),
    );

    assert!(
        with_margin_lines.len() > no_margin_lines.len(),
        "html margin-left must reserve width before wrapping: no_margin={no_margin_lines:?} with_margin={with_margin_lines:?}"
    );
}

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
