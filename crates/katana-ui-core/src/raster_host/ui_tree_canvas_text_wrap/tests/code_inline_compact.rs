use super::*;

pub(super) fn assert_compact_inline_code_wraps_like_viewer_surface(
    font_role: &str,
    text_role: &str,
) {
    let text = concat!(
        "This is a very long line to verify horizontal scrolling or word wrapping. ",
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 repeated. ",
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"
    );
    let theme = compact_inline_code_theme();
    let facade = UiCoreFacade::new(theme.clone());
    let body_renderer = TextRenderer::load(&facade, "body");
    let code_renderer = TextRenderer::load(&facade, "code");
    let node = compact_inline_code_node(text, font_role, text_role);
    let metrics = UiTreeTextMetrics::for_node_with_typography(
        &node,
        UiTreeDocumentTypography::from_theme(&theme),
    );
    let renderers = SpanTextRenderers::new(&body_renderer, &code_renderer);
    let lines = UiTreeTextWrap::span_lines(
        renderers,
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

    assert!(
        (2..=3).contains(&lines.len()),
        "compact code wrap line count must stay within platform font bounds: lines={lines:?}"
    );
    assert_inline_code_lines_fit(&lines, renderers, metrics);
}

pub(super) fn compact_inline_code_theme() -> ThemeSnapshot {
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
    theme
}

pub(super) fn compact_inline_code_node(text: &str, font_role: &str, text_role: &str) -> UiNode {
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

pub(super) fn assert_inline_code_lines_fit(
    lines: &[Vec<UiTextSpan>],
    renderers: SpanTextRenderers<'_>,
    metrics: UiTreeTextMetrics,
) {
    for line in lines {
        let width = line
            .iter()
            .map(|span| span_width(renderers, span, metrics, false))
            .sum::<usize>();
        assert!(
            width <= 1168,
            "wrapped inline code line must fit export surface width: width={width} line={line:?}"
        );
    }
}

#[test]
fn alert_plain_text_wraps_body_like_export_surface() {
    let theme = ThemeSnapshot::light();
    let facade = UiCoreFacade::new(theme);
    let renderer = TextRenderer::load(&facade, "body");
    let node = UiNode::new(
        UiNodeKind::Text,
        concat!(
            "Note\n",
            "Highlights information that users should take into account, even when skimming."
        ),
    )
    .text(UiTextProps {
        role: "alert".to_string(),
        wrap: UiTextWrapMode::Wrap,
        ..UiTextProps::default()
    });
    let metrics = UiTreeTextMetrics::for_node(&node);

    let lines = UiTreeTextWrap::plain_lines(
        &renderer,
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

    assert_eq!(3, lines.len(), "lines={lines:?}");
    assert_eq!("Note", lines[0]);
    assert_eq!(
        "Highlights information that users should take into account",
        lines[1]
    );
    assert_eq!(", even when skimming.", lines[2]);
}
