use super::*;

#[test]
fn actual_egui_range_icon_marker_owns_bounds_hits_accesskit_and_artifact()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let source = "日本語\n⭐️\n第三行";
    let marker = TextSurfaceAutomaticGutterRangeOverride {
        byte_start: "日本語\n".len(),
        byte_end: "日本語\n⭐️".len(),
        start_anchor: TextSurfaceGutterRangeStartAnchor::ContainingLine,
        marker_id: "range.marker".to_string(),
        priority: 10,
        accessibility_label: "範囲 marker ⭐️".to_string(),
        accessibility_description: Some("KUC marker bounds".to_string()),
        visual_role: "range-marker".to_string(),
        icon: Some(UiIconProps::new(
            "<svg viewBox=\"0 0 8 8\"><path fill=\"#E53935\" d=\"M0 0h4v8H0z\"/><path fill=\"#1E88E5\" d=\"M4 0h4v8H4z\"/></svg>",
        )),
    };
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("range-marker").value(source),
        UiTextSpan::emoji_marked_spans(source, Default::default()),
        TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
    ));
    let mut presentation = TextSurfacePresentation::from_props(surface.props());
    presentation.automatic_gutter =
        Some(TextSurfaceAutomaticGutterPresentation::new().override_range(marker.clone()));
    assert!(surface.synchronize_presentation(presentation));

    let (full_output, first) =
        run_frame_with_full_output(&context, &mut adapter, &mut surface, Vec::new())?;
    let gutter = first
        .record
        .frame
        .gutter
        .iter()
        .find(|row| row.marker_id.as_deref() == Some("range.marker"))
        .expect("range marker did not resolve against the actual UTF-8 layout");
    let marker_bounds = gutter
        .marker_bounds
        .expect("icon marker must provide KUC-derived marker bounds");
    assert_ne!(gutter.bounds, marker_bounds);
    assert!(marker_bounds.x >= gutter.bounds.x);
    assert!(marker_bounds.y >= gutter.bounds.y);
    let marker_texture = first
        .artifact
        .paint_plan
        .operations
        .iter()
        .find_map(|operation| match (&operation.layer, &operation.kind) {
            (
                EguiTextSurfaceDrawLayer::Gutter,
                TextSurfacePaintOperationKind::Texture { bounds, texture },
            ) if *bounds == marker_bounds => Some(texture),
            _ => None,
        })
        .expect("KUC paint plan must place SVG texture at marker bounds");
    let (pixels, remainder) = marker_texture.rgba_pixels.as_chunks::<4>();
    assert!(remainder.is_empty());
    assert!(
        pixels
            .iter()
            .any(|pixel| { pixel[3] == u8::MAX && pixel[0] != pixel[1] && pixel[1] != pixel[2] })
    );
    assert_eq!(first.record, first.artifact.record);
    assert_eq!(64, first.artifact.frame_record_hash.len());
    assert_eq!(64, first.artifact.paint_plan_hash.len());
    let update = full_output
        .platform_output
        .accesskit_update
        .expect("actual egui frame must publish the marker AccessKit node");
    let accesskit_marker = update
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| {
            node.role() == egui::accesskit::Role::Button
                && node.label() == Some("範囲 marker ⭐️")
                && node.bounds().is_some_and(|bounds| {
                    bounds.x0 == f64::from(marker_bounds.x)
                        && bounds.y0 == f64::from(marker_bounds.y)
                        && bounds.x1
                            == f64::from(
                                marker_bounds.x.saturating_add_unsigned(marker_bounds.width),
                            )
                        && bounds.y1
                            == f64::from(
                                marker_bounds
                                    .y
                                    .saturating_add_unsigned(marker_bounds.height),
                            )
                })
        })
        .expect("marker-specific AccessKit node was not published");
    let accesskit_bounds = accesskit_marker
        .bounds()
        .expect("marker-specific AccessKit node must expose marker bounds");
    assert_eq!(accesskit_bounds.x0, f64::from(marker_bounds.x));
    assert_eq!(
        accesskit_bounds.x1,
        f64::from(marker_bounds.x.saturating_add_unsigned(marker_bounds.width))
    );
    assert_eq!(accesskit_bounds.y0, f64::from(marker_bounds.y));
    assert_eq!(
        accesskit_bounds.y1,
        f64::from(
            marker_bounds
                .y
                .saturating_add_unsigned(marker_bounds.height)
        )
    );

    let marker_point = center_bounds(marker_bounds);
    let (marker_hover, marker_press, marker_click) =
        complete_primary_click(&context, &mut adapter, &mut surface, marker_point)?;
    assert_no_gutter_activation(&marker_hover);
    assert_no_gutter_activation(&marker_press);
    assert_eq!(
        [TextSurfaceEvent::GutterMarkerActivated {
            logical_row: gutter.logical_row,
            marker_id: "range.marker".to_string(),
        }],
        marker_click.events.as_slice()
    );
    let row_point = egui::pos2(gutter.bounds.x as f32 + 1.0, gutter.bounds.y as f32 + 1.0);
    let (row_hover, row_press, row_click) =
        complete_primary_click(&context, &mut adapter, &mut surface, row_point)?;
    assert_no_gutter_activation(&row_hover);
    assert_no_gutter_activation(&row_press);
    assert_eq!(
        [TextSurfaceEvent::GutterRowActivated {
            logical_row: gutter.logical_row,
        }],
        row_click.events.as_slice()
    );

    let repeated = run_frame(&context, &mut adapter, &mut surface, Vec::new())?;
    assert_eq!(
        first.artifact.frame_record_hash,
        repeated.artifact.frame_record_hash
    );
    assert_eq!(
        first.artifact.paint_plan_hash,
        repeated.artifact.paint_plan_hash
    );

    let updated = "前置\n日本語\n⭐️\n第三行";
    let mut updated_presentation = TextSurfacePresentation::from_props(surface.props());
    updated_presentation.value = updated.to_string();
    updated_presentation.spans = UiTextSpan::emoji_marked_spans(updated, Default::default());
    updated_presentation.automatic_gutter = Some(
        TextSurfaceAutomaticGutterPresentation::new().override_range(
            TextSurfaceAutomaticGutterRangeOverride {
                byte_start: "前置\n日本語\n".len(),
                byte_end: "前置\n日本語\n⭐️".len(),
                ..marker
            },
        ),
    );
    assert!(surface.synchronize_presentation(updated_presentation));
    let updated_frame = run_frame(&context, &mut adapter, &mut surface, Vec::new())?;
    assert_eq!(
        Some(2),
        updated_frame
            .record
            .frame
            .gutter
            .iter()
            .find(|row| row.marker_id.as_deref() == Some("range.marker"))
            .map(|row| row.logical_row)
    );
    Ok(())
}
