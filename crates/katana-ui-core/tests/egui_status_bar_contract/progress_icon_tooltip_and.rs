use super::*;

#[test]
fn progress_icon_tooltip_and_popover_are_rasterized_and_one_shot() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter =
        EguiStatusBarAdapter::new("status-full-contract").map_err(|error| error.to_string())?;
    let mut status =
        StatusBar::new("状態")
            .mode(StatusBarMode::MultiSegment)
            .segment(
                StatusBarSegment::new("build", "⭐️ 進捗")
                    .icon("⚙️")
                    .tooltip("ビルドの状態")
                    .progress(
                        ProgressMeterSpec::new(ProgressMeterShape::Linear, 65)
                            .label("65%")
                            .tone(UiTone::Accent)
                            .tooltip("進捗率"),
                    )
                    .popover(StatusBarPopoverSpec::new("ビルド", "日本語の詳細 ⭐️")),
            )
            .segment(StatusBarSegment::new("disabled", "無効").interactive(false))
            .segment(StatusBarSegment::new("ring", "リング").progress(
                ProgressMeterSpec::new(ProgressMeterShape::Ring, 75).tone(UiTone::Success),
            ))
            .segment(StatusBarSegment::new("pie", "円形").progress(
                ProgressMeterSpec::new(ProgressMeterShape::Pie, 40).tone(UiTone::Warning),
            ));

    let (first, first_events) = frame(
        &context,
        &mut adapter,
        &mut status,
        vec![egui::Event::PointerMoved(egui::pos2(30.0, 12.0))],
    )?;
    assert!(
        first_events.is_empty(),
        "hover without a hit must not dispatch an event"
    );
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.width > 0)
    );
    let plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "retained plan".to_owned())?;
    let fills = plan
        .operations
        .iter()
        .filter_map(|operation| match operation.kind {
            StatusBarPaintOperationKind::Fill { bounds, color_rgba } => Some((bounds, color_rgba)),
            StatusBarPaintOperationKind::Texture { .. } => None,
        })
        .collect::<Vec<_>>();
    assert!(
        fills
            .iter()
            .any(|(_, color)| *color == [100, 175, 255, 255])
    );
    assert!(plan.operations.iter().any(|operation| matches!(
        &operation.kind,
        StatusBarPaintOperationKind::Texture { texture, .. }
            if texture.identity.starts_with("status-bar-progress:ring:")
    )));
    assert!(plan.operations.iter().any(|operation| matches!(
        &operation.kind,
        StatusBarPaintOperationKind::Texture { texture, .. }
            if texture.identity.starts_with("status-bar-progress:pie:")
    )));
    assert!(first.platform_output.accesskit_update.is_some());

    let target = first
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(node_id, node)| (node.label() == Some("⭐️ 進捗")).then_some(*node_id))
        })
        .ok_or_else(|| "popover segment AccessKit target".to_owned())?;
    let (_, open_events) = frame(
        &context,
        &mut adapter,
        &mut status,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: target,
                data: None,
            },
        )],
    )?;
    assert_eq!(
        open_events,
        vec![
            StatusBarEvent::SegmentPressed { id: "build".into() },
            StatusBarEvent::SegmentPopoverOpened { id: "build".into() },
            StatusBarEvent::SegmentTooltipShown { id: "build".into() },
        ]
    );
    let opened_plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "opened retained plan".to_owned())?;
    assert!(opened_plan.operations.iter().any(|operation| {
        matches!(operation.kind, StatusBarPaintOperationKind::Texture { ref texture, .. } if texture.identity.starts_with("status-bar-overlay:"))
    }));
    let mut overlay_bounds = opened_plan
        .operations
        .iter()
        .filter_map(|operation| match &operation.kind {
            StatusBarPaintOperationKind::Texture { bounds, texture }
                if texture.identity.starts_with("status-bar-overlay:") =>
            {
                Some(*bounds)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        overlay_bounds.len(),
        2,
        "opened popover must rasterize title and body"
    );
    overlay_bounds.sort_by_key(|rect| rect.y);
    assert!(
        !rects_overlap(overlay_bounds[0], overlay_bounds[1]),
        "popover title/body textures must not overlap"
    );
    assert!(
        overlay_bounds[0].y + overlay_bounds[0].height as i32 <= overlay_bounds[1].y,
        "popover title/body should be stacked in layout order"
    );

    let (_, close_events) = frame(
        &context,
        &mut adapter,
        &mut status,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    )?;
    assert_eq!(
        close_events,
        vec![StatusBarEvent::SegmentPopoverClosed { id: "build".into() }]
    );
    let (_, no_events) = frame(&context, &mut adapter, &mut status, Vec::new())?;
    assert!(
        no_events.is_empty(),
        "transport must be one-shot after close: {no_events:?}"
    );
    Ok(())
}
