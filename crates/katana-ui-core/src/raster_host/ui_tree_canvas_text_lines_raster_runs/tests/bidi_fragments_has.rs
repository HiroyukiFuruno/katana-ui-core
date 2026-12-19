use super::*;

#[test]
fn empty_mixed_line_has_no_positioned_bidi_fragments() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let body_renderer = TextRenderer::load(&facade, "body");
    let code_renderer = TextRenderer::load(&facade, "code").with_raster_config(
        PlatformTextRasterConfig::default(),
        PlatformTextFaceSelection::CandidateChain,
    );
    let line = vec![
        UiTextSpan::plain(""),
        UiTextSpan {
            text: String::new(),
            style: UiTextSpanStyle {
                inline_code: true,
                ..UiTextSpanStyle::default()
            },
            link_target: String::new(),
        },
    ];
    let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "fixture"));
    assert!(
        visual_span_positions(
            SpanTextRenderers::new(&body_renderer, &code_renderer),
            &line,
            metrics,
            0,
        )
        .is_none()
    );
}

#[test]
fn ltr_mixed_line_has_no_positioned_bidi_fragments() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let body_renderer = TextRenderer::load(&facade, "body");
    let code_renderer = TextRenderer::load(&facade, "code").with_raster_config(
        PlatformTextRasterConfig::default(),
        PlatformTextFaceSelection::CandidateChain,
    );
    let line = vec![
        UiTextSpan::plain("plain "),
        UiTextSpan {
            text: "code".to_owned(),
            style: UiTextSpanStyle {
                inline_code: true,
                ..UiTextSpanStyle::default()
            },
            link_target: String::new(),
        },
    ];
    let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "fixture"));

    assert!(
        visual_span_positions(
            SpanTextRenderers::new(&body_renderer, &code_renderer),
            &line,
            metrics,
            0,
        )
        .is_none()
    );
}

#[test]
fn neutral_inline_code_group_keeps_rtl_context_when_body_shares_its_visual_range() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let body_renderer = TextRenderer::load(&facade, "body");
    let code_renderer = TextRenderer::load(&facade, "code").with_raster_config(
        PlatformTextRasterConfig::default(),
        PlatformTextFaceSelection::CandidateChain,
    );
    let line = vec![
        UiTextSpan::plain("אבג "),
        UiTextSpan {
            text: "(".to_owned(),
            style: UiTextSpanStyle {
                inline_code: true,
                ..UiTextSpanStyle::default()
            },
            link_target: String::new(),
        },
    ];
    let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "fixture"));

    let positioned = visual_span_positions(
        SpanTextRenderers::new(&body_renderer, &code_renderer),
        &line,
        metrics,
        0,
    )
    .expect("mixed bidi/code line must use visual span geometry");
    let code = positioned
        .iter()
        .find(|span| span.line_span_index == 1)
        .expect("inline-code fragment geometry");
    assert_eq!(
        Some("\u{2067}".to_owned()),
        code.bidi_context
            .as_ref()
            .map(|context| context.prefix.clone())
    );
    assert_eq!(
        Some("\u{2069}".to_owned()),
        code.bidi_context
            .as_ref()
            .map(|context| context.suffix.clone())
    );
    assert!(
        code.resolved_rtl,
        "the full visual run must retain its RTL level"
    );
}

#[test]
fn inline_code_group_keeps_rlo_context_when_controls_are_in_adjacent_spans() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let body_renderer = TextRenderer::load(&facade, "body");
    let code_renderer = TextRenderer::load(&facade, "code").with_raster_config(
        PlatformTextRasterConfig::default(),
        PlatformTextFaceSelection::CandidateChain,
    );
    let line = vec![
        UiTextSpan::plain("\u{202e}A"),
        UiTextSpan {
            text: "CODE".to_owned(),
            style: UiTextSpanStyle {
                inline_code: true,
                monospace: true,
                ..UiTextSpanStyle::default()
            },
            link_target: String::new(),
        },
        UiTextSpan::plain("Z\u{202c}"),
    ];
    let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "fixture"));

    let positioned = visual_span_positions(
        SpanTextRenderers::new(&body_renderer, &code_renderer),
        &line,
        metrics,
        0,
    )
    .expect("split RLO inline-code line must use visual span geometry");
    let code = positioned
        .iter()
        .find(|span| span.line_span_index == 1)
        .expect("inline-code fragment geometry");

    assert_rlo_inline_code_context(code);
}
