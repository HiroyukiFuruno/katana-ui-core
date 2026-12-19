use super::*;

pub(super) fn activate_marker(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    paint_style: &TextSurfacePaintStyle,
) -> Result<(), EguiTextSurfaceError> {
    let (full, moved) = run_frame_with_full_output_and_paint_style(
        context,
        adapter,
        surface,
        vec![egui::Event::Key {
            key: egui::Key::ArrowDown,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        }],
        paint_style,
    )?;
    let active_row = moved
        .record
        .frame
        .gutter
        .iter()
        .find(|row| row.logical_row == 1)
        .expect("ArrowDown 後に marker 行が存在するはず");
    assert!(
        active_row.active,
        "ArrowDown must activate the marker row; caret={}, selection=({}, {}), events={:?}",
        moved.record.frame.caret,
        moved.record.frame.selection_start,
        moved.record.frame.selection_end,
        moved.events
    );
    assert_eq!(Some("gutter.star-marker"), active_row.marker_id.as_deref());
    assert_gutter_fill_color(&moved, active_row.bounds, ACTIVE_GUTTER_BACKGROUND);
    let active_target = moved
        .record
        .frame
        .accessibility
        .gutter_targets
        .iter()
        .find(|target| {
            matches!(
                target.target,
                TextSurfaceAccessibilityTarget::GutterRow { logical_row }
                    if logical_row == active_row.logical_row
            )
        })
        .expect("active gutter row must have a KUC accessibility target");
    assert_eq!(active_target.bounds, active_row.bounds);
    assert!(active_target.active);
    assert!(active_target.hovered);
    let update = full
        .platform_output
        .accesskit_update
        .expect("raw input with AccessKit must emit update");
    let matching_node = update
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| {
            node.role() == egui::accesskit::Role::Button
                && node.label() == Some(active_target.label.as_str())
                && node.bounds().is_some_and(|bounds| {
                    bounds.x0 == f64::from(active_row.bounds.x)
                        && bounds.y0 == f64::from(active_row.bounds.y)
                        && bounds.x1
                            == f64::from(
                                active_row
                                    .bounds
                                    .x
                                    .saturating_add_unsigned(active_row.bounds.width),
                            )
                        && bounds.y1
                            == f64::from(
                                active_row
                                    .bounds
                                    .y
                                    .saturating_add_unsigned(active_row.bounds.height),
                            )
                })
        })
        .expect("active gutter row must be published as an AccessKit node");
    let matching_bounds = matching_node
        .bounds()
        .expect("active gutter accesskit node has bounds");
    assert_eq!(matching_bounds.y0, f64::from(active_row.bounds.y));
    let marker_bounds = active_row
        .marker_bounds
        .expect("range marker row must expose marker bounds");
    let (marker_hover, marker_press, marker_click) =
        complete_primary_click(context, adapter, surface, center_bounds(marker_bounds))?;
    assert_no_gutter_activation(&marker_hover);
    assert_no_gutter_activation(&marker_press);
    assert!(marker_click.events.iter().any(|event| {
        matches!(
            event,
            TextSurfaceEvent::GutterMarkerActivated { logical_row: 1, marker_id }
                if marker_id == "gutter.star-marker"
        )
    }));

    let (_, scrolled) = run_frame_with_full_output_and_paint_style(
        context,
        adapter,
        surface,
        vec![
            egui::Event::PointerMoved(center_bounds(moved.record.frame.viewport_bounds)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, 48.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::default(),
            },
        ],
        paint_style,
    )?;
    let scroll_y = scrolled.record.frame.viewport.scroll_y;
    assert!(scroll_y > 0, "wheel RawInput must change KUC scroll_y");
    assert!(scrolled.events.iter().any(|event| {
        matches!(
            event,
            TextSurfaceEvent::Scrolled {
                scroll_x: 0,
                scroll_y: event_scroll_y,
            } if *event_scroll_y == scroll_y
        )
    }));
    Ok(())
}
