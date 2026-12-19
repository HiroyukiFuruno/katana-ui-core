use super::*;

pub(super) fn assert_preview_sample_lines(text: &str, lines: &[Vec<UiTextSpan>]) {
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

#[test]
fn compact_export_document_code_wraps_like_viewer_surface() {
    assert_compact_inline_code_wraps_like_viewer_surface("document-code", "document-export-body");
}

pub(super) fn compact_code_wrapped_lines(
    font_role: &str,
    text_role: &str,
) -> (Vec<Vec<UiTextSpan>>, Vec<usize>) {
    let text = concat!(
        "This is a very long line to verify horizontal scrolling or word wrapping. ",
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 repeated. ",
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"
    );
    let mut theme = ThemeSnapshot::light();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    theme.fonts.push(FontToken {
        name: "code".to_string(),
        family: FontFamily::Monospace,
        size: 12.0,
        weight: 400,
    });
    let facade = UiCoreFacade::new(theme.clone());
    let body_renderer = TextRenderer::load(&facade, "body");
    let code_renderer = TextRenderer::load(&facade, "code");
    let node = compact_code_node(text, font_role, text_role);
    let metrics = UiTreeTextMetrics::for_node_with_typography(
        &node,
        UiTreeDocumentTypography::from_theme(&theme),
    );

    let lines = UiTreeTextWrap::span_lines(
        SpanTextRenderers::new(&body_renderer, &code_renderer),
        &node,
        56,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 1280,
            height: 160,
            scroll_y: 0.0,
        },
        metrics,
    );
    let widths = lines
        .iter()
        .map(|line| compact_code_line_width(&body_renderer, &code_renderer, line, metrics))
        .collect();
    (lines, widths)
}

pub(super) fn compact_code_node(text: &str, font_role: &str, text_role: &str) -> UiNode {
    UiNode::new(UiNodeKind::Text, text)
        .font_role(font_role)
        .common(UiCommonProps::default().width(UiDimension::Px(1168)))
        .text(UiTextProps {
            role: text_role.to_string(),
            wrap: UiTextWrapMode::Wrap,
            spans: vec![UiTextSpan {
                text: text.to_string(),
                style: UiTextSpanStyle {
                    monospace: true,
                    inline_code: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: String::new(),
            }],
            ..UiTextProps::default()
        })
}

pub(super) fn compact_code_line_width(
    body_renderer: &TextRenderer,
    code_renderer: &TextRenderer,
    line: &[UiTextSpan],
    metrics: UiTreeTextMetrics,
) -> usize {
    line.iter()
        .map(|span| {
            span_width(
                SpanTextRenderers::new(body_renderer, code_renderer),
                span,
                metrics,
                false,
            )
        })
        .sum()
}

pub(super) fn assert_compact_code_lines(lines: &[Vec<UiTextSpan>], widths: &[usize]) {
    assert!(
        (2..=3).contains(&lines.len()),
        "compact code wrap line count must stay within platform font bounds: lines={lines:?}"
    );
    for (line, width) in lines.iter().zip(widths) {
        assert!(
            *width <= 1168,
            "wrapped inline code line must fit export surface width: width={width} line={line:?}"
        );
    }
}
