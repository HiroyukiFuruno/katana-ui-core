use super::*;

#[test]
fn code_override_invalidates_existing_scroll_measurements() {
    let code = text(true);
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 180,
            viewport_height: 140,
            content_height: 1000,
            offset_y: 120,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(code.clone())
                .child(code),
        );
    let previous = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let _ = pixels(&previous, &root);
    let configured =
        previous.with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    let fresh = UiTreeCanvasRenderer::new(ThemeSnapshot::dark())
        .with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    assert_eq!(pixels(&fresh, &root), pixels(&configured, &root));
    assert_eq!(
        fresh.viewport_node_hit_rects(&root, area()),
        configured.viewport_node_hit_rects(&root, area())
    );
}

#[test]
fn mixed_plain_and_code_runs_use_the_configured_code_face() {
    let default = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let configured = UiTreeCanvasRenderer::new(ThemeSnapshot::dark())
        .with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    let body = UiTextSpan {
        text: "A ".into(),
        style: UiTextSpanStyle {
            color_rgba: [255, 0, 0, 255],
            ..UiTextSpanStyle::default()
        },
        link_target: String::new(),
    };
    let code = UiTextSpan {
        text: "WWWiii".into(),
        style: UiTextSpanStyle {
            monospace: true,
            color_rgba: [0, 255, 0, 255],
            ..UiTextSpanStyle::default()
        },
        link_target: String::new(),
    };
    let mixed = UiNode::new(UiNodeKind::Text, "").text(UiTextProps {
        spans: vec![body.clone(), code.clone()],
        ..UiTextProps::default()
    });
    let configured_pixels = pixels(&configured, &mixed);
    let body_only = UiNode::new(UiNodeKind::Text, "").text(UiTextProps {
        spans: vec![body],
        ..UiTextProps::default()
    });
    let code_only = UiNode::new(UiNodeKind::Text, "").text(UiTextProps {
        spans: vec![code.clone()],
        ..UiTextProps::default()
    });

    let mixed_body_pixels = red_pixels(&configured_pixels);
    let body_only_pixels = red_pixels(&pixels(&default, &body_only));
    let mixed_code_pixels = green_pixels(&configured_pixels);
    let code_only_pixels = green_pixels(&pixels(&configured, &code_only));
    assert!(!mixed_body_pixels.is_empty());
    assert!(!mixed_code_pixels.is_empty());
    assert_eq!(mixed_body_pixels, body_only_pixels);
    assert_eq!(mixed_code_pixels, code_only_pixels);
    assert!(mixed.props().text.spans[1].style.monospace);
}

#[test]
fn adjacent_rtl_plain_and_code_runs_reverse_within_one_visual_run() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark())
        .with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    let node = UiNode::new(UiNodeKind::Text, "").text(UiTextProps {
        spans: vec![styled_span("אבג ", false), styled_span("דהו", true)],
        ..UiTextProps::default()
    });
    let mut canvas = Canvas::new(180, 140, 0);
    renderer.render(&mut canvas, &node, area());

    let runs = canvas.text_runs();
    assert_eq!(
        ["אבג ", "דהו"],
        runs.iter()
            .map(|run| run.text())
            .collect::<Vec<_>>()
            .as_slice()
    );
    assert!(
        runs[1].x() < runs[0].x(),
        "RTL code must be left of preceding RTL body"
    );
    let y = runs[0].y() + runs[0].height() / 2;
    let right = runs.iter().map(|run| run.right()).max().unwrap_or(0);
    assert_eq!(
        Some("אבג דהו".to_owned()),
        canvas.copy_text_in_selection(Some((0, y)), Some((right, y)))
    );
}

#[test]
fn mixed_direction_plain_run_splits_at_visual_boundaries_around_inline_code() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark())
        .with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    let node = UiNode::new(UiNodeKind::Text, "").text(UiTextProps {
        spans: vec![
            styled_span("אבג abc ", false),
            styled_span("CODE", true),
            styled_span(" דהו", false),
        ],
        ..UiTextProps::default()
    });
    let mut canvas = Canvas::new(180, 140, 0);
    renderer.render(&mut canvas, &node, area());

    let runs = canvas.text_runs();
    assert_eq!(
        ["אבג ", "abc ", "CODE", " דהו"],
        runs.iter()
            .map(|run| run.text())
            .collect::<Vec<_>>()
            .as_slice()
    );
    assert!(
        runs[3].x() < runs[1].x() && runs[1].x() < runs[2].x() && runs[2].x() < runs[0].x(),
        "each visual-range fragment must surround inline code in visual order"
    );
    let y = runs[0].y() + runs[0].height() / 2;
    let right = runs.iter().map(|run| run.right()).max().unwrap_or(0);
    assert_eq!(
        Some("אבג abc CODE דהו".to_owned()),
        canvas.copy_text_in_selection(Some((0, y)), Some((right, y)))
    );
}
