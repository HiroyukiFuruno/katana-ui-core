use super::*;

#[test]
fn body_text_metrics_match_document_surface() {
    let node: UiNode = Text::new("body").text_role("body").into();
    let metrics = UiTreeTextMetrics::for_node(&node);

    assert_eq!(24.0, metrics.font_size);
    assert_eq!(34, metrics.line_height);
    assert_eq!(31, metrics.underline_offset);
    assert_eq!(17, metrics.strikethrough_offset);
    assert!(metrics.strikethrough_offset < metrics.underline_offset);
}

#[test]
fn alert_text_metrics_keep_export_surface_top_padding() {
    let node: UiNode = Text::new("Tip\nbody").text_role("alert").into();
    let metrics = UiTreeTextMetrics::for_node(&node);

    assert_eq!(16, metrics.top_margin);
}

#[test]
fn table_text_metrics_use_export_surface_table_line_height() {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-code".to_string(),
        family: FontFamily::Monospace,
        size: 12.0,
        weight: 400,
    });
    let node: UiNode = Text::new("A | B\n1 | 2").text_role("table").into();
    let typography = UiTreeDocumentTypography::from_theme(&theme);
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);

    assert_eq!(12.0, metrics.font_size);
    assert_eq!(19, metrics.line_height);
}

#[test]
fn compact_alert_metrics_keep_export_surface_body_spacing() {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let node: UiNode = Text::new("Tip\nbody").text_role("alert").into();
    let typography = UiTreeDocumentTypography::from_theme(&theme);
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);

    assert_eq!(28, metrics.line_height);
    assert_eq!(9, metrics.top_margin);
}

#[test]
fn compact_html_body_metrics_match_export_surface_origin() {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let node: UiNode = Text::new("html").text_role("html-centered").into();
    let typography = UiTreeDocumentTypography::from_theme(&theme);
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);

    assert_eq!(14.0, metrics.font_size);
    assert_eq!(23, metrics.line_height);
    assert_eq!(0, metrics.top_margin);
}

#[test]
fn compact_html_preview_body_metrics_match_katana_preview_origin() {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let node: UiNode = Text::new("html").text_role("html-centered-preview").into();
    let typography = UiTreeDocumentTypography::from_theme(&theme);
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);

    assert_eq!(13.0, metrics.font_size);
    assert_eq!(21, metrics.line_height);
    assert_eq!(0, metrics.top_margin);
}

#[test]
fn compact_html_heading_metrics_match_katana_preview_origin() {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let node: UiNode = Text::new("Heading")
        .text_role("heading-html-centered")
        .into();
    let typography = UiTreeDocumentTypography::from_theme(&theme);
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);

    assert!((metrics.font_size - 21.0).abs() < 0.01);
    assert_eq!(40, metrics.line_height);
    assert_eq!(12, metrics.top_margin);
}

#[test]
fn document_heading_metrics_keep_katana_scale_at_preview_font_14() {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let node: UiNode = Text::new("Heading").text_role("heading-2").into();
    let typography = UiTreeDocumentTypography::from_theme(&theme);
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);

    assert!((metrics.font_size - 19.83).abs() < 0.02);
    assert_eq!(34, metrics.line_height);
}

#[test]
fn long_heading_2_metrics_keep_katana_preview_vertical_origin() {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let node: UiNode = Text::new("Long Heading").text_role("heading-2-long").into();
    let typography = UiTreeDocumentTypography::from_theme(&theme);
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);

    assert!((metrics.font_size - 19.83).abs() < 0.02);
    assert_eq!(34, metrics.line_height);
    assert_eq!(23, metrics.top_margin);
}

#[test]
fn export_surface_heading_1_and_2_roles_use_their_dedicated_metrics() {
    let heading_1: UiNode = Text::new("Heading").text_role("heading-export").into();
    let heading_2: UiNode = Text::new("Heading").text_role("heading-2-export").into();

    let heading_1_metrics = UiTreeTextMetrics::for_node(&heading_1);
    let heading_2_metrics = UiTreeTextMetrics::for_node(&heading_2);

    assert!(heading_1_metrics.font_size > heading_2_metrics.font_size);
    assert!(heading_1_metrics.line_height > heading_2_metrics.line_height);
}
