use super::*;

#[test]
fn mixed_rtl_inline_code_preserves_visual_order_at_a_document_baseline() {
    use katana_ui_core::raster_host::{UiTreeDocumentTypography, UiTreeTextRoleBaselineTypography};

    let typography = UiTreeDocumentTypography::default()
        .with_body_baseline(UiTreeTextRoleBaselineTypography::new(20.0, 32.5, 24.25));
    let renderer =
        UiTreeCanvasRenderer::with_document_typography(ThemeSnapshot::dark(), typography)
            .with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    let node = UiNode::new(UiNodeKind::Text, "").text(UiTextProps {
        role: "paragraph".into(),
        spans: vec![
            styled_span("אבג ", false),
            styled_span("code", true),
            styled_span(" דהו", false),
        ],
        ..UiTextProps::default()
    });
    let mut canvas = Canvas::new(180, 140, 0);
    renderer.render(&mut canvas, &node, area());

    let runs = canvas.text_runs();
    assert_eq!(
        ["אבג ", "code", " דהו"],
        runs.iter()
            .map(|run| run.text())
            .collect::<Vec<_>>()
            .as_slice()
    );
    assert!(
        runs[2].x() < runs[1].x(),
        "trailing RTL body must be left of inline code"
    );
    assert!(
        runs[1].x() < runs[0].x(),
        "inline code must be left of leading RTL body"
    );
    let y = runs[0].y() + runs[0].height() / 2;
    let right = runs.iter().map(|run| run.right()).max().unwrap_or(0);
    assert_eq!(
        Some("אבג code דהו".to_owned()),
        canvas.copy_text_in_selection(Some((0, y)), Some((right, y)))
    );
}

#[test]
fn mixed_rtl_inline_code_link_hit_tracks_its_visual_raster_run() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark())
        .with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    let node = UiNode::new(UiNodeKind::Text, "").text(UiTextProps {
        spans: vec![
            styled_span("\u{202e}ABCDEFGHIJ", false),
            UiTextSpan {
                text: "CODE".into(),
                style: UiTextSpanStyle {
                    inline_code: true,
                    monospace: true,
                    underline: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: "https://example.test/code".into(),
            },
            styled_span("Z\u{202c}", false),
        ],
        ..UiTextProps::default()
    });
    let single_line_area = UiTreeRenderArea {
        width: 10_000,
        ..area()
    };
    let mut canvas = Canvas::new(single_line_area.width, single_line_area.height, 0);
    renderer.render(&mut canvas, &node, single_line_area);

    let code_run = canvas
        .text_runs()
        .iter()
        .find(|run| run.text() == "CODE")
        .expect("code raster run");
    let link_hit = renderer
        .document_host_action_hit_rects(&node, single_line_area)
        .into_iter()
        .find(|hit| hit.action.payload == "https://example.test/code")
        .expect("code link hit");
    assert_eq!(code_run.x(), link_hit.rect.x);
    assert!(
        code_run.right() <= link_hit.rect.x + link_hit.rect.width + 1,
        "code={:?}, hit={:?}",
        (code_run.x(), code_run.right()),
        (link_hit.rect.x, link_hit.rect.x + link_hit.rect.width),
    );
}

#[test]
fn code_first_run_preserves_following_body_pixels_and_decoration_baseline() {
    use katana_ui_core::raster_host::{UiTreeDocumentTypography, UiTreeTextRoleBaselineTypography};
    let typography = UiTreeDocumentTypography::default()
        .with_body_baseline(UiTreeTextRoleBaselineTypography::new(20.0, 32.5, 24.25));
    let configured =
        UiTreeCanvasRenderer::with_document_typography(ThemeSnapshot::dark(), typography)
            .with_code_text_raster_config(
                PlatformTextRasterConfig::default(),
                PlatformTextFaceSelection::CandidateChain,
            );
    let body = UiTextSpan {
        text: "Body".into(),
        style: UiTextSpanStyle {
            color_rgba: [255, 0, 0, 255],
            underline: true,
            ..UiTextSpanStyle::default()
        },
        link_target: String::new(),
    };
    let code = UiTextSpan {
        text: "ii".into(),
        style: UiTextSpanStyle {
            color_rgba: [0, 255, 0, 255],
            monospace: true,
            ..UiTextSpanStyle::default()
        },
        link_target: String::new(),
    };
    let node = |spans| {
        UiNode::new(UiNodeKind::Text, "").text(UiTextProps {
            role: "markdown-paragraph".into(),
            spans,
            ..UiTextProps::default()
        })
    };
    let expected = red_pixels(&pixels(&configured, &node(vec![body.clone()])));
    let actual = red_pixels(&pixels(&configured, &node(vec![code, body])));
    assert!(!expected.is_empty());
    assert_eq!(expected, actual);
}
