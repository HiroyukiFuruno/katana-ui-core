use super::*;

#[test]
fn mixed_inline_code_selection_copies_a_single_logical_line() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark())
        .with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    let code = UiTextSpan {
        text: "code".into(),
        style: UiTextSpanStyle {
            monospace: true,
            ..UiTextSpanStyle::default()
        },
        link_target: String::new(),
    };
    let node = UiNode::new(UiNodeKind::Text, "").text(UiTextProps {
        spans: vec![UiTextSpan::plain("A "), code, UiTextSpan::plain(" B")],
        ..UiTextProps::default()
    });
    let mut canvas = Canvas::new(180, 140, 0);
    renderer.render(&mut canvas, &node, area());
    let runs = canvas.text_runs();
    assert_eq!(3, runs.len());
    assert!(runs.iter().all(|run| run.y() == runs[0].y()));
    let start = (runs[0].x(), runs[0].y() + runs[0].height() / 2);
    let last = &runs[2];
    let end = (last.right(), last.y() + last.height() / 2);
    assert_eq!(
        Some("A code B".to_owned()),
        canvas.copy_text_in_selection(Some(start), Some(end))
    );
}

#[test]
fn mixed_rtl_neutral_inline_code_keeps_its_resolved_rtl_context() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark())
        .with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    let node = UiNode::new(UiNodeKind::Text, "").text(UiTextProps {
        spans: vec![
            styled_span("אבג ", false),
            styled_span("[]", true),
            styled_span(" דהו", false),
        ],
        ..UiTextProps::default()
    });
    let mut canvas = Canvas::new(180, 140, 0);
    renderer.render(&mut canvas, &node, area());

    let runs = canvas.text_runs();
    assert_eq!(
        ["אבג ", "[]", " דהו"],
        runs.iter()
            .map(|run| run.text())
            .collect::<Vec<_>>()
            .as_slice()
    );
    assert!(
        runs[2].x() < runs[1].x() && runs[1].x() < runs[0].x(),
        "a neutral code fragment must remain in the full line's RTL visual order"
    );
    let y = runs[0].y() + runs[0].height() / 2;
    let right = runs.iter().map(|run| run.right()).max().unwrap_or(0);
    assert_eq!(
        Some("אבג [] דהו".to_owned()),
        canvas.copy_text_in_selection(Some((0, y)), Some((right, y)))
    );
}

#[test]
fn mixed_rtl_inline_code_keeps_split_rlo_context_without_exposing_controls() {
    use katana_ui_core::raster_host::{UiTreeDocumentTypography, UiTreeTextRoleBaselineTypography};

    let typography = UiTreeDocumentTypography::default()
        .with_body_baseline(UiTreeTextRoleBaselineTypography::new(20.0, 32.5, 24.25));
    let renderer =
        UiTreeCanvasRenderer::with_document_typography(ThemeSnapshot::dark(), typography)
            .with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    let code_style = UiTextSpanStyle {
        color_rgba: [0, 255, 0, 255],
        inline_code: true,
        monospace: true,
        ..UiTextSpanStyle::default()
    };
    let actual = UiNode::new(UiNodeKind::Text, "").text(UiTextProps {
        role: "paragraph".into(),
        spans: vec![
            styled_span("\u{202e}A", false),
            UiTextSpan {
                text: "CODE".into(),
                style: code_style,
                link_target: String::new(),
            },
            styled_span("Z\u{202c}", false),
        ],
        ..UiTextProps::default()
    });
    let mut actual_canvas = Canvas::new(180, 140, 0);
    renderer.render(&mut actual_canvas, &actual, area());
    let actual_code_run = actual_canvas
        .text_runs()
        .iter()
        .find(|run| run.text() == "CODE")
        .expect("actual code raster run");

    let y = actual_code_run
        .y()
        .saturating_add(actual_code_run.height() / 2);
    for (start, end) in [
        (actual_code_run.x(), actual_code_run.right()),
        (actual_code_run.right(), actual_code_run.x()),
    ] {
        assert_eq!(
            Some("CODE".to_owned()),
            actual_canvas.copy_text_in_selection(Some((start, y)), Some((end, y))),
            "the visible code fragment must remain selectable without its shaping controls"
        );
    }
}
