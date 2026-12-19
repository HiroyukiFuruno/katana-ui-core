use super::*;

#[test]
fn code_padding_and_explicit_height_override_the_document_metric_defaults() {
    let node = UiNode::new(UiNodeKind::Text, "let value = 1;")
        .text(UiTextProps {
            role: "code".to_string(),
            ..UiTextProps::default()
        })
        .common(
            UiCommonProps::default()
                .padding(UiEdgeInsets {
                    top: UiDimension::px(9),
                    ..UiEdgeInsets::default()
                })
                .height(UiDimension::px(28)),
        );

    let metrics = UiTreeTextMetrics::for_node(&node);

    assert_eq!(9, metrics.top_margin);
    assert_eq!(28, metrics.background_height);
}

#[test]
fn explicit_document_role_typography_keeps_font_line_height_and_baseline_independent() {
    let body = UiTreeTextRoleBaselineTypography::new(16.5, 23.0, 0.0);
    let heading = UiTreeTextRoleBaselineTypography::new(23.4, 34.0, 8.0);
    let document_typography = UiTreeDocumentTypographyOverrides::new()
        .with_body_baseline(body)
        .with_heading_2_baseline(heading)
        .with_heading_3_baseline(UiTreeTextRoleBaselineTypography::new(22.0, 30.0, 7.0));
    let body_node: UiNode = Text::new("body").text_role("body").into();
    let heading_node: UiNode = Text::new("Long Heading").text_role("heading-2-long").into();
    let heading_3_node: UiNode = Text::new("Heading").text_role("heading-3").into();

    let theme = ThemeSnapshot::dark();
    let typography =
        UiTreeDocumentTypography::from_theme_with_document_typography(&theme, document_typography);
    let body_metrics = UiTreeTextMetrics::for_node_with_typography(&body_node, typography);
    let heading_metrics = UiTreeTextMetrics::for_node_with_typography(&heading_node, typography);
    let heading_3_metrics =
        UiTreeTextMetrics::for_node_with_typography(&heading_3_node, typography);

    assert_eq!(16.5, body_metrics.font_size);
    assert_eq!(23, body_metrics.line_height);
    assert_eq!(23.0, body_metrics.line_box_height);
    assert_eq!(0, body_metrics.top_margin);
    assert_eq!(Some(0.0), body_metrics.baseline_from_line_box_top);
    assert_eq!(23.4, heading_metrics.font_size);
    assert_eq!(34, heading_metrics.line_height);
    assert_eq!(34.0, heading_metrics.line_box_height);
    assert_eq!(0, heading_metrics.top_margin);
    assert_eq!(Some(8.0), heading_metrics.baseline_from_line_box_top);
    assert_eq!(22.0, heading_3_metrics.font_size);
    assert_eq!(30, heading_3_metrics.line_height);
    assert_eq!(30.0, heading_3_metrics.line_box_height);
    assert_eq!(0, heading_3_metrics.top_margin);
    assert_eq!(Some(7.0), heading_3_metrics.baseline_from_line_box_top);
}

#[test]
fn explicit_higher_heading_typography_preserves_unconfigured_role_metrics() {
    let document_typography = UiTreeDocumentTypographyOverrides::new()
        .with_heading_4_baseline(UiTreeTextRoleBaselineTypography::new(17.507, 26.5, 15.5))
        .with_heading_5_baseline(UiTreeTextRoleBaselineTypography::new(16.338, 24.5, 14.5))
        .with_heading_6_baseline(UiTreeTextRoleBaselineTypography::new(15.169, 23.0, 13.5));
    let theme = ThemeSnapshot::dark();
    let configured =
        UiTreeDocumentTypography::from_theme_with_document_typography(&theme, document_typography);

    assert_configured_headings(configured);

    let theme_typography = UiTreeDocumentTypography::from_theme(&theme);
    for role in ["heading-3", "heading-7"] {
        let node: UiNode = Text::new(role).text_role(role).into();
        assert_eq!(
            UiTreeTextMetrics::for_node_with_typography(&node, theme_typography),
            UiTreeTextMetrics::for_node_with_typography(&node, configured),
            "{role} must retain its existing metrics"
        );
    }

    let no_heading_4 = UiTreeDocumentTypography::from_theme_with_document_typography(
        &theme,
        UiTreeDocumentTypographyOverrides::new()
            .with_heading_5_baseline(UiTreeTextRoleBaselineTypography::new(16.338, 24.5, 14.5)),
    );
    let heading_4: UiNode = Text::new("H4").text_role("heading-4").into();
    assert_eq!(
        UiTreeTextMetrics::for_node_with_typography(&heading_4, theme_typography),
        UiTreeTextMetrics::for_node_with_typography(&heading_4, no_heading_4),
        "heading-4 without an explicit override must retain its prior metrics"
    );
}

pub(super) fn assert_configured_headings(configured: UiTreeDocumentTypography) {
    for (role, font_size, line_box_height, baseline) in [
        ("heading-4", 17.507, 26.5, 15.5),
        ("heading-5", 16.338, 24.5, 14.5),
        ("heading-6", 15.169, 23.0, 13.5),
    ] {
        let node: UiNode = Text::new(role).text_role(role).into();
        let metrics = UiTreeTextMetrics::for_node_with_typography(&node, configured);
        assert_eq!(font_size, metrics.font_size, "{role} font size");
        assert_eq!(line_box_height, metrics.line_box_height, "{role} line box");
        assert_eq!(
            line_box_height.ceil() as usize,
            metrics.line_height,
            "{role} height"
        );
        assert_eq!(
            Some(baseline),
            metrics.baseline_from_line_box_top,
            "{role} baseline"
        );
    }
}

#[test]
fn legacy_higher_heading_typography_resolves_each_exact_role() {
    let document_typography = UiTreeDocumentTypographyOverrides::new()
        .with_heading_4(UiTreeTextRoleTypography::new(17.0, 27, 1))
        .with_heading_5(UiTreeTextRoleTypography::new(16.0, 25, 2))
        .with_heading_6(UiTreeTextRoleTypography::new(15.0, 23, 3));
    let typography = UiTreeDocumentTypography::from_theme_with_document_typography(
        &ThemeSnapshot::dark(),
        document_typography,
    );

    for (role, font_size, line_height, top_margin) in [
        ("heading-4", 17.0, 27, 1),
        ("heading-5", 16.0, 25, 2),
        ("heading-6", 15.0, 23, 3),
    ] {
        let node: UiNode = Text::new(role).text_role(role).into();
        let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);

        assert_eq!(font_size, metrics.font_size, "{role} font size");
        assert_eq!(line_height, metrics.line_height, "{role} line height");
        assert_eq!(
            line_height as f32, metrics.line_box_height,
            "{role} line box"
        );
        assert_eq!(top_margin, metrics.top_margin, "{role} top margin");
        assert_eq!(None, metrics.baseline_from_line_box_top, "{role} baseline");
    }
}
