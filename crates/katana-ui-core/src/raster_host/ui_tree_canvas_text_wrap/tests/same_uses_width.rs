use super::*;

#[test]
fn paragraph_wrap_uses_the_same_font_size_as_its_drawn_width() {
    let text = "MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMM";
    let mut theme = ThemeSnapshot::light();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let facade = UiCoreFacade::new(theme.clone());
    let renderer = TextRenderer::load(&facade, "document-body");
    let span = UiTextSpan::plain(text);
    let node = UiNode::new(UiNodeKind::Text, text).text(UiTextProps {
        role: "paragraph".to_string(),
        spans: vec![span.clone()],
        wrap: UiTextWrapMode::Wrap,
        ..UiTextProps::default()
    });
    let metrics = UiTreeTextMetrics::for_node_with_typography(
        &node,
        UiTreeDocumentTypography::from_theme(&theme),
    );
    let renderers = SpanTextRenderers::new(&renderer, &renderer);
    let drawn_width = span_width(renderers, &span, metrics, false);
    assert!(drawn_width > super::super::MIN_TEXT_WIDTH);
    let lines = UiTreeTextWrap::span_lines(
        renderers,
        &node,
        0,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: drawn_width + 1,
            height: 120,
            scroll_y: 0.0,
        },
        metrics,
    );
    assert_eq!(
        1,
        lines.len(),
        "a fitting paragraph must not inflate its wrap font"
    );
    assert_eq!(
        text,
        lines[0]
            .iter()
            .map(|part| part.text.as_str())
            .collect::<String>()
    );
}

#[test]
fn plain_line_helpers_preserve_empty_and_multiline_content() {
    assert_eq!(vec![String::new()], alert_plain_lines(""));
    assert_eq!(vec![String::new()], fixed_char_chunks("", 4));

    let lines = span_no_wrap_lines(&[UiTextSpan::plain("\u{2029}alpha\r\nbeta\u{2028}\ngamma")]);
    assert_eq!(5, lines.len());
    assert!(lines[0].is_empty());
    assert_eq!("alpha", lines[1][0].text);
    assert_eq!("beta", lines[2][0].text);
    assert!(lines[3].is_empty());
    assert_eq!("gamma", lines[4][0].text);
}

#[test]
fn plain_line_cache_clears_at_capacity_before_inserting() {
    PLAIN_LINE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.clear();
        for index in 0..MAX_PLAIN_LINE_CACHE_ENTRIES {
            cache.insert(
                cache_key(format!("existing-{index}")),
                vec![WrappedTextLine {
                    content: "old".to_string(),
                    separator_before: String::new(),
                    separator_is_explicit: false,
                }],
            );
        }
    });

    let key = cache_key("replacement".to_string());
    let replacement = WrappedTextLine {
        content: "new".to_string(),
        separator_before: String::new(),
        separator_is_explicit: false,
    };
    remember_plain_lines(key.clone(), std::slice::from_ref(&replacement));

    PLAIN_LINE_CACHE.with(|cache| {
        let cache = cache.borrow();
        assert_eq!(1, cache.len());
        assert_eq!(Some(&vec![replacement]), cache.get(&key));
    });
}

pub(super) fn cache_key(node_id: String) -> PlainLineCacheKey {
    PlainLineCacheKey {
        node_id,
        label: "label".to_string(),
        role: "body".to_string(),
        font_role: "body".to_string(),
        wrap: true,
        width: 120,
        font_size_bits: 14.0_f32.to_bits(),
        line_height: 20,
        renderer_identity: (
            PlatformFontCatalogFingerprint::from_bytes([0; 32]),
            PlatformTextFaceSelection::System,
        ),
    }
}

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
fn compact_inline_code_wraps_like_viewer_surface() {
    assert_compact_inline_code_wraps_like_viewer_surface("code", "body");
}
