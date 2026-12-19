use super::*;

#[test]
fn soft_wrapped_public_surface_exposes_one_gutter_target_per_logical_row() {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let source = "soft wrapped text ".repeat(12);
    let mut surface = TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("soft-wrap-gutter-public").value(&source),
            UiTextSpan::emoji_marked_spans(&source, Default::default()),
            TextSurfaceViewport::new(0, 0, 160, 160),
        )
        .gutter(TextSurfaceGutter::new(24).automatic_numbered()),
    );
    let mut presentation = TextSurfacePresentation::from_props(surface.props());
    presentation.automatic_gutter = Some(
        TextSurfaceAutomaticGutterPresentation::new().override_range(
            TextSurfaceAutomaticGutterRangeOverride {
                byte_start: 0,
                byte_end: source.len(),
                start_anchor: TextSurfaceGutterRangeStartAnchor::ContainingLine,
                marker_id: "soft-wrap-marker".to_owned(),
                priority: 1,
                accessibility_label: "wrapped line marker".to_owned(),
                accessibility_description: None,
                visual_role: "wrapped".to_owned(),
                icon: None,
            },
        ),
    );
    assert!(surface.synchronize_presentation(presentation));
    let rendered = run_frame(&context, &mut adapter, &mut surface, Vec::new())
        .expect("soft-wrapped public surface should render");
    let visible_rows = &rendered.record.frame.visible_logical_rows;
    assert!(rendered.record.frame.content_bounds.height > LINE_HEIGHT as u32);
    assert_eq!(visible_rows, &[0]);
    let gutter_rows = &rendered.record.frame.gutter;
    let accessibility_rows = &rendered.record.frame.accessibility.gutter_targets;
    assert_eq!(gutter_rows.len(), 1);
    assert_eq!(gutter_rows[0].logical_row, 0);
    assert_eq!(
        gutter_rows[0].bounds.y,
        rendered.record.frame.content_bounds.y
    );
    assert_eq!(gutter_rows[0].display_label, "1");
    assert_eq!(
        gutter_rows[0].marker_id.as_deref(),
        Some("soft-wrap-marker")
    );
    assert_eq!(accessibility_rows.len(), 2);
    let marker_targets = accessibility_rows
        .iter()
        .filter_map(|node| match &node.target {
            TextSurfaceAccessibilityTarget::GutterMarker {
                logical_row,
                marker_id,
            } => Some((*logical_row, marker_id.as_str(), node.bounds)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(marker_targets.len(), 1);
    assert_eq!(marker_targets[0].0, 0);
    assert_eq!(marker_targets[0].1, "soft-wrap-marker");
    assert_eq!(
        marker_targets[0].2,
        gutter_rows[0]
            .marker_bounds
            .unwrap_or(gutter_rows[0].bounds)
    );
    assert!(
        gutter_rows
            .windows(2)
            .all(|rows| rows[0].logical_row < rows[1].logical_row)
    );
    assert!(gutter_rows.windows(2).all(|rows| {
        rows[0]
            .bounds
            .y
            .saturating_add_unsigned(rows[0].bounds.height)
            <= rows[1].bounds.y
    }));
    assert_eq!(
        gutter_rows
            .iter()
            .map(|row| row.logical_row)
            .collect::<Vec<_>>(),
        accessibility_rows
            .iter()
            .filter_map(|row| match &row.target {
                katana_ui_core::text_surface::TextSurfaceAccessibilityTarget::GutterRow {
                    logical_row,
                } => Some(*logical_row),
                _ => None,
            })
            .collect::<Vec<_>>()
    );
}
