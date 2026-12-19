use super::*;

#[test]
fn paragraph_centering_note_stays_single_line_at_preview_font_14() {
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
fn paragraph_intro_wraps_like_preview_font_14() {
    let text = "This document is a comprehensive sample that exercises every rendering feature of KatanA. Open it in KatanA's preview pane to visually verify that all elements render correctly.";
    let lines = preview_font_14_lines(text);

    assert!(
        (1..=2).contains(&lines.len()),
        "preview font metrics must keep this sample within two lines: lines={lines:?}"
    );
    let rendered_lines = lines
        .iter()
        .map(|line| {
            line.iter()
                .map(|segment| segment.text.as_str())
                .collect::<String>()
        })
        .collect::<Vec<_>>();
    assert!(
        rendered_lines.iter().all(|line| !line.trim().is_empty()),
        "wrapped lines must not introduce empty visual lines: lines={rendered_lines:?}"
    );
    assert_eq!(
        text.split_whitespace().collect::<Vec<_>>(),
        rendered_lines
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
    );
}

pub(super) fn preview_font_14_lines(text: &str) -> Vec<Vec<UiTextSpan>> {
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
    UiTreeTextWrap::span_lines(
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
    )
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

#[test]
fn compact_document_code_wraps_like_viewer_surface() {
    assert_compact_inline_code_wraps_like_viewer_surface("document-code", "body");
}

#[test]
fn compact_export_document_code_wraps_like_viewer_surface() {
    assert_compact_inline_code_wraps_like_viewer_surface("document-code", "document-export-body");
}
