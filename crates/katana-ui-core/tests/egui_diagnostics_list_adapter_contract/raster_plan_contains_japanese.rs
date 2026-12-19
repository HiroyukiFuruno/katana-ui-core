use super::*;

#[test]
fn raster_plan_contains_japanese_emoji_location_and_quickfix_without_labels() -> Result<(), String>
{
    let context = egui::Context::default();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("diagnostics-raster").map_err(|error| error.to_string())?;
    let mut diagnostics = diagnostics();
    let (_, events) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    assert!(events.is_empty());
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.text.contains("⭐️"))
    );
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.text.contains("src/lib.rs:3:12"))
    );
    let plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "adapter-local diagnostics plan".to_string())?;
    assert!(plan.operations.iter().any(|operation| matches!(
        operation.kind,
        DiagnosticsListPaintOperationKind::Texture { .. }
    )));
    assert!(!plan.operations.is_empty());
    let composed = ArtifactCompositor::compose(ArtifactCompositeRequest {
        canvas: ArtifactCanvasBounds::new(plan.surface_bounds),
        plans: &[ArtifactPaintPlanRef::DiagnosticsList(plan)],
    })
    .map_err(|error| {
        format!("diagnostics plan composes through the KUC artifact compositor: {error}")
    })?;
    assert!(composed.non_transparent_pixel_count > 0);
    Ok(())
}

#[test]
fn raw_input_keyboard_actions_return_existing_core_events() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-keyboard")
        .map_err(|error| error.to_string())?;
    let mut diagnostics = diagnostics();
    let (initial, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let warning = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(id, node)| {
                (node.role() == egui::accesskit::Role::ListItem
                    && node
                        .label()
                        .is_some_and(|label| label.contains("未使用の値")))
                .then_some(*id)
            })
        })
        .ok_or_else(|| "warning diagnostics AccessKit node".to_string())?;
    let (_, focused) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: warning,
                data: None,
            },
        )],
    )?;
    assert!(
        matches!(focused.as_slice(), [DiagnosticsListEvent::DiagnosticSelected { id }] if id.as_str() == "warning")
    );
    let (_, selected) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::Key {
            key: egui::Key::ArrowUp,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    )?;
    assert!(
        matches!(selected.as_slice(), [DiagnosticsListEvent::DiagnosticSelected { id }] if id.as_str() == "error")
    );
    let (_, navigated) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    )?;
    assert!(
        matches!(navigated.as_slice(), [DiagnosticsListEvent::NavigateRequested { id }] if id.as_str() == "error")
    );
    let (_, fixed) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::Key {
            key: egui::Key::Space,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    )?;
    assert!(
        matches!(fixed.as_slice(), [DiagnosticsListEvent::DiagnosticFixApplied { id }] if id.as_str() == "error")
    );
    let (_, previous_error) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::Key {
            key: egui::Key::F8,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers {
                shift: true,
                ..egui::Modifiers::NONE
            },
        }],
    )?;
    assert!(matches!(
        previous_error.as_slice(),
        [DiagnosticsListEvent::DiagnosticSelected { id }] if id.as_str() == "error"
    ));
    Ok(())
}
