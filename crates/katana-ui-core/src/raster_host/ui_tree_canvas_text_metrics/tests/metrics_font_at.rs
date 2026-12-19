use super::*;

#[test]
fn code_text_metrics_keep_raster_line_height_at_compact_font() {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-code".to_string(),
        family: FontFamily::Monospace,
        size: 12.0,
        weight: 400,
    });
    let node: UiNode = Text::new("fn main() {\n    println!(\"Hello\");\n}")
        .text_role("code")
        .into();
    let typography = UiTreeDocumentTypography::from_theme(&theme);
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);

    assert_eq!(12.0, metrics.font_size);
    assert_eq!(19, metrics.line_height);
}

#[test]
fn document_metrics_can_follow_theme_document_font_tokens() {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 18.0,
        weight: 400,
    });
    let node: UiNode = Text::new("body").text_role("body").into();
    let typography = UiTreeDocumentTypography::from_theme(&theme);
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);

    assert_eq!(18.0, metrics.font_size);
    assert_eq!(27, metrics.line_height);
}

#[test]
fn document_body_metrics_use_compact_export_surface_height_at_preview_font_14() {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let node: UiNode = Text::new("body").text_role("body").into();
    let typography = UiTreeDocumentTypography::from_theme(&theme);
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);

    assert!((metrics.font_size - 14.0).abs() < 0.01);
    assert_eq!(23, metrics.line_height);
    assert_eq!(0, metrics.top_margin);
}

#[test]
fn document_heading_1_metrics_match_katana_markdown_preview_at_preview_font_14() {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let node: UiNode = Text::new("Heading").text_role("heading").into();
    let typography = UiTreeDocumentTypography::from_theme(&theme);
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);

    assert!((metrics.font_size - 21.0).abs() < 0.02);
    assert_eq!(40, metrics.line_height);
}

#[test]
fn invalid_document_role_typography_keeps_theme_derived_metrics() {
    let node: UiNode = Text::new("body").text_role("body").into();
    let theme = ThemeSnapshot::dark();
    let theme_typography = UiTreeDocumentTypography::from_theme(&theme);
    let invalid_override = UiTreeDocumentTypographyOverrides::new()
        .with_body(UiTreeTextRoleTypography::new(0.0, 23, 0));
    let invalid_typography =
        UiTreeDocumentTypography::from_theme_with_document_typography(&theme, invalid_override);

    assert_eq!(
        UiTreeTextMetrics::for_node_with_typography(&node, theme_typography),
        UiTreeTextMetrics::for_node_with_typography(&node, invalid_typography)
    );
}

#[test]
fn export_surface_heading_3_metrics_match_kdv_export_surface_at_preview_font_14() {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let node: UiNode = Text::new("Heading").text_role("heading-3-export").into();
    let typography = UiTreeDocumentTypography::from_theme(&theme);
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);

    assert!((metrics.font_size - 16.33).abs() < 0.02);
    assert_eq!(30, metrics.line_height);
}

#[test]
fn invalid_typography_scales_leave_text_metrics_unchanged() {
    let mut metrics = UiTreeTextMetrics::for_role("body");
    let original = metrics;

    metrics.add_scaled_top_margin(f32::NAN);
    metrics.add_scaled_long_heading_2_top_margin(0.0);
    metrics.scale_document_text_font(-1.0, 20);
    metrics.scale_document_font(f32::INFINITY);

    assert_eq!(original.font_size, metrics.font_size);
    assert_eq!(original.line_height, metrics.line_height);
    assert_eq!(original.top_margin, metrics.top_margin);
    assert_eq!(original.background_height, metrics.background_height);
}

#[test]
fn compact_heading_metrics_keep_raster_line_height_inside_clip() {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let typography = UiTreeDocumentTypography::from_theme(&theme);

    for role in ["heading-2", "heading-3"] {
        let node: UiNode = Text::new("Heading").text_role(role).into();
        let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);
        let raster_line_height = (metrics.font_size * 1.45).ceil() as usize;

        assert!(
            metrics.line_height >= raster_line_height,
            "{role} line height {} must contain raster height {raster_line_height}",
            metrics.line_height
        );
    }
}
