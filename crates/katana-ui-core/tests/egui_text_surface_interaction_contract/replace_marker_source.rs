use super::*;

pub(super) fn replace_marker_source(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    paint_style: &TextSurfacePaintStyle,
    source: &str,
) -> Result<(), EguiTextSurfaceError> {
    let replaced_source = format!("先頭\n{source}");
    let mut replacement = TextSurfacePresentation::from_props(surface.props());
    replacement.value = replaced_source.clone();
    replacement.spans = UiTextSpan::emoji_marked_spans(&replacement.value, Default::default());
    let marker_start = replaced_source
        .find("⭐️")
        .expect("marker source text must exist");
    replacement.automatic_gutter = Some(
        TextSurfaceAutomaticGutterPresentation::new()
            .override_range(TextSurfaceAutomaticGutterRangeOverride {
                byte_start: marker_start,
                byte_end: marker_start + "⭐️".len(),
                marker_id: "gutter.star-marker".to_string(),
                priority: 10,
                accessibility_label: "スター行 marker".to_string(),
                accessibility_description: Some("marker line for raw input proof".to_string()),
                visual_role: "star-marker".to_string(),
                icon: Some(UiIconProps::new(
                    "<svg viewBox=\"0 0 8 8\"><path fill=\"#E53935\" d=\"M0 0h4v8H0z\"/><path fill=\"#1E88E5\" d=\"M4 0h4v8H4z\"/></svg>",
                )),
                start_anchor: TextSurfaceGutterRangeStartAnchor::ContainingLine,
            }),
    );
    replacement
        .automatic_gutter
        .as_mut()
        .expect("gutter should be configured")
        .hovered_rows = vec![100, 2, 2];
    assert!(surface.synchronize_presentation(replacement));
    let (replacement_full, replaced) = run_frame_with_full_output_and_paint_style(
        context,
        adapter,
        surface,
        Vec::new(),
        paint_style,
    )?;
    assert_eq!(replaced_source, surface.state().text_area.value);
    assert!(replaced.record.frame.layout_identity.contains("⭐️"));
    let hovered_marker = replaced
        .record
        .frame
        .gutter
        .iter()
        .find(|row| row.marker_id.as_deref() == Some("gutter.star-marker"))
        .expect("source replacement must resolve the marker against its new KUC row");
    assert_eq!(2, hovered_marker.logical_row);
    assert!(hovered_marker.hovered);
    assert_gutter_fill_color(&replaced, hovered_marker.bounds, HOVERED_GUTTER_BACKGROUND);
    let hovered_target = replaced
        .record
        .frame
        .accessibility
        .gutter_targets
        .iter()
        .find(|target| {
            matches!(
                target.target,
                TextSurfaceAccessibilityTarget::GutterRow { logical_row }
                    if logical_row == hovered_marker.logical_row
            )
        })
        .expect("hovered gutter row must have a KUC accessibility target");
    assert_eq!(hovered_target.bounds, hovered_marker.bounds);
    assert_eq!(hovered_target.active, hovered_marker.active);
    assert!(hovered_target.hovered);
    assert!(
        replaced
            .record
            .frame
            .gutter
            .iter()
            .all(|row| row.logical_row != 100),
        "invalid source-replacement hover row must not synthesize geometry"
    );
    let replacement_update = replacement_full
        .platform_output
        .accesskit_update
        .expect("source replacement must publish AccessKit");
    let replacement_node = replacement_update
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| {
            node.role() == egui::accesskit::Role::Button
                && node.label() == Some(hovered_target.label.as_str())
                && node.bounds().is_some_and(|bounds| {
                    bounds.x0 == f64::from(hovered_target.bounds.x)
                        && bounds.x1
                            == f64::from(
                                hovered_target
                                    .bounds
                                    .x
                                    .saturating_add_unsigned(hovered_target.bounds.width),
                            )
                })
        })
        .expect("hovered gutter row must be published as an AccessKit node");
    let replacement_bounds = replacement_node
        .bounds()
        .expect("hovered gutter accesskit node has bounds");
    assert_eq!(replacement_bounds.y0, f64::from(hovered_marker.bounds.y));
    assert_eq!(replaced.record, replaced.artifact.record);
    Ok(())
}
