use super::*;

#[path = "retained_viewport_scrolls_many/reveal_and_reset.rs"]
mod reveal_and_reset;
use reveal_and_reset::assert_reveal_and_reset;
#[path = "retained_viewport_scrolls_many/keyboard_scroll_regression.rs"]
mod keyboard_scroll_regression;
use keyboard_scroll_regression::assert_keyboard_scroll_regression;

#[test]
fn retained_viewport_scrolls_many_items_and_republishes_only_visible_targets() -> Result<(), String>
{
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-virtualized")
        .map_err(|error| error.to_string())?;
    let mut diagnostics = many_diagnostics();

    let (initial, _) = frame_at_pointer(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    assert_eq!(adapter.scroll_y(), 0.0);
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|e| e.text.contains("項目 0"))
    );
    assert!(
        !adapter
            .raster_evidence()
            .iter()
            .any(|e| e.text.contains("項目 8"))
    );
    let stale_item = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(id, node)| {
                (node.role() == egui::accesskit::Role::ListItem
                    && node.label().is_some_and(|label| label.contains("項目 0")))
                .then_some(*id)
            })
        })
        .ok_or_else(|| "first visible item AccessKit node".to_string())?;
    let scroll_target = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.role() == egui::accesskit::Role::List).then_some(*id))
        })
        .ok_or_else(|| "scroll viewport AccessKit node".to_string())?;
    let initial_frame = ArtifactCompositor::compose(ArtifactCompositeRequest {
        canvas: ArtifactCanvasBounds::new(
            adapter
                .artifact_paint_plan()
                .ok_or_else(|| "initial diagnostics plan".to_string())?
                .surface_bounds,
        ),
        plans: &[ArtifactPaintPlanRef::DiagnosticsList(
            adapter
                .artifact_paint_plan()
                .ok_or_else(|| "initial diagnostics plan".to_string())?,
        )],
    })
    .map_err(|error| format!("initial diagnostics artifact: {error}"))?;

    let (_, wheel_events) = frame_at_pointer(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -120.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        }],
    )?;
    assert!(wheel_events.is_empty());
    assert!(adapter.scroll_y() > 0.0);
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|e| e.text.contains("項目 4"))
    );
    assert!(
        !adapter
            .raster_evidence()
            .iter()
            .any(|e| e.text.contains("項目 0"))
    );
    let scrolled_plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "scrolled diagnostics plan".to_string())?;
    let scrolled_frame = ArtifactCompositor::compose(ArtifactCompositeRequest {
        canvas: ArtifactCanvasBounds::new(scrolled_plan.surface_bounds),
        plans: &[ArtifactPaintPlanRef::DiagnosticsList(scrolled_plan)],
    })
    .map_err(|error| format!("scrolled diagnostics artifact: {error}"))?;
    assert_ne!(initial_frame.pixel_hash, scrolled_frame.pixel_hash);
    assert!(scrolled_plan.operations.iter().all(|operation| {
        operation.clip_bounds.y >= scrolled_plan.surface_bounds.y
            && operation.clip_bounds.y + operation.clip_bounds.height as i32
                <= scrolled_plan.surface_bounds.y + scrolled_plan.surface_bounds.height as i32
    }));

    let (_, stale_events) = frame_at_pointer(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: stale_item,
                data: None,
            },
        )],
    )?;
    assert!(
        stale_events.is_empty(),
        "offscreen target must be rejected: {stale_events:?}"
    );

    let (_, accesskit_events) = frame_at_pointer(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::ScrollDown,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: scroll_target,
                data: None,
            },
        )],
    )?;
    assert!(accesskit_events.is_empty());
    assert!(adapter.scroll_y() > 100.0);
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|e| e.text.contains("⭐️"))
    );
    assert_reveal_and_reset(
        &context,
        &mut adapter,
        &mut diagnostics,
        stale_item,
        scroll_target,
    )?;
    assert_keyboard_scroll_regression(&context, &mut adapter, &mut diagnostics)?;
    Ok(())
}
