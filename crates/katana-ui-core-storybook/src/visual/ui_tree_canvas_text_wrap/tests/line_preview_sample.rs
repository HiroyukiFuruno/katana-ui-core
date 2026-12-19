use super::*;

#[test]
fn plain_line_helpers_preserve_empty_and_multiline_content() {
    assert_eq!(vec![String::new()], alert_plain_lines(""));
    assert_eq!(vec![String::new()], fixed_char_chunks("", 4));

    let lines = span_no_wrap_lines(&[UiTextSpan::plain("\nalpha\n\nbeta")]);
    assert_eq!(4, lines.len());
    assert!(lines[0].is_empty());
    assert_eq!("alpha", lines[1][0].text);
    assert!(lines[2].is_empty());
    assert_eq!("beta", lines[3][0].text);
}

#[test]
fn plain_line_cache_clears_at_capacity_before_inserting() {
    PLAIN_LINE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.clear();
        for index in 0..MAX_PLAIN_LINE_CACHE_ENTRIES {
            cache.insert(
                cache_key(format!("existing-{index}")),
                vec!["old".to_string()],
            );
        }
    });

    let key = cache_key("replacement".to_string());
    remember_plain_lines(key.clone(), &["new".to_string()]);

    PLAIN_LINE_CACHE.with(|cache| {
        let cache = cache.borrow();
        assert_eq!(1, cache.len());
        assert_eq!(Some(&vec!["new".to_string()]), cache.get(&key));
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
    }
}

#[test]
fn katana_sample_centering_note_stays_single_line_at_preview_font_14() {
    let text = "↑ \"English | 日本語\" should appear on the same line, centered.";
    let mut theme = ThemeSnapshot::light();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let facade = UiCoreFacade::new(theme.clone());
    let renderer = TextRenderer::load(&facade, "body");
    let node = UiNode::new(UiNodeKind::Text, text).text(UiTextProps {
        role: "body".to_string(),
        spans: vec![UiTextSpan {
            text: text.to_string(),
            style: UiTextSpanStyle::default(),
            link_target: String::new(),
        }],
        wrap: UiTextWrapMode::Wrap,
        ..UiTextProps::default()
    });
    let metrics = UiTreeTextMetrics::for_node_with_typography(
        &node,
        UiTreeDocumentTypography::from_theme(&theme),
    );

    let lines = UiTreeTextWrap::span_lines(
        SpanTextRenderers::new(&renderer, &renderer),
        &node,
        16,
        UiTreeRenderArea {
            x: 16,
            y: 0,
            width: 1248,
            height: 120,
            scroll_y: 0.0,
        },
        metrics,
    );

    assert_eq!(1, lines.len(), "lines={lines:?}");
    let rendered = lines[0]
        .iter()
        .map(|segment| segment.text.as_str())
        .collect::<String>();
    assert_eq!(text, rendered);
}

#[test]
fn katana_sample_intro_wraps_like_preview_font_14() {
    let (text, lines) = preview_sample_wrapped_lines();
    assert_preview_sample_lines(&text, &lines);
}

pub(super) fn preview_sample_wrapped_lines() -> (String, Vec<Vec<UiTextSpan>>) {
    let text = "This document is a comprehensive sample that exercises every rendering feature of KatanA. Open it in KatanA's preview pane to visually verify that all elements render correctly.";
    let mut theme = ThemeSnapshot::light();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let facade = UiCoreFacade::new(theme.clone());
    let renderer = TextRenderer::load(&facade, "document-body");
    let node = UiNode::new(UiNodeKind::Text, text).text(UiTextProps {
        role: "body".to_string(),
        spans: vec![UiTextSpan {
            text: text.to_string(),
            style: UiTextSpanStyle::default(),
            link_target: String::new(),
        }],
        wrap: UiTextWrapMode::Wrap,
        ..UiTextProps::default()
    });
    let metrics = UiTreeTextMetrics::for_node_with_typography(
        &node,
        UiTreeDocumentTypography::from_theme(&theme),
    );

    let lines = UiTreeTextWrap::span_lines(
        SpanTextRenderers::new(&renderer, &renderer),
        &node,
        0,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 1280,
            height: 120,
            scroll_y: 0.0,
        },
        metrics,
    );
    (text.to_string(), lines)
}

#[test]
fn compact_inline_code_wraps_like_viewer_surface() {
    assert_compact_inline_code_wraps_like_viewer_surface("code", "body");
}

#[test]
fn compact_document_code_wraps_like_viewer_surface() {
    assert_compact_inline_code_wraps_like_viewer_surface("document-code", "body");
}
