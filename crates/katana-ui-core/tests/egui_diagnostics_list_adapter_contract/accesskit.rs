use super::*;

#[test]
fn disabled_parent_rejects_scroll_accesskit_and_wheel_then_reenables_once() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("disabled-scroll").map_err(|error| error.to_string())?;
    let mut diagnostics = many_diagnostics();
    let (initial, _) = frame_at_pointer(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let target = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(id, node)| {
                (node.role() == egui::accesskit::Role::List
                    && node.supports_action(egui::accesskit::Action::ScrollDown))
                .then_some(*id)
            })
        })
        .ok_or_else(|| "scroll AccessKit node".to_string())?;

    let (disabled, events) = frame_with_enabled(
        &context,
        &mut adapter,
        &mut diagnostics,
        accesskit_scroll(target, egui::accesskit::Action::ScrollDown),
        false,
    )?;
    assert!(events.is_empty());
    assert_eq!(adapter.scroll_y(), 0.0);
    let node = disabled
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (*id == target).then_some(node))
        })
        .ok_or_else(|| "disabled scroll AccessKit node".to_string())?;
    assert!(node.is_disabled());
    assert!(!node.supports_action(egui::accesskit::Action::ScrollDown));

    let (_, wheel_events) = frame_with_enabled(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![
            egui::Event::PointerMoved(egui::pos2(400.0, 100.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -120.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        false,
    )?;
    assert!(wheel_events.is_empty());
    assert_eq!(adapter.scroll_y(), 0.0);

    let (_, events) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        accesskit_scroll(target, egui::accesskit::Action::ScrollDown),
    )?;
    assert!(events.is_empty());
    assert!(adapter.scroll_y() > 0.0);
    Ok(())
}

#[test]
fn accesskit_click_severity_filter_toggles_filter_state() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-severity-filter")
        .map_err(|error| error.to_string())?;
    let mut diagnostics = diagnostics();
    let initial = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?.0;
    let warning_filter = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(id, node)| {
                (node.role() == egui::accesskit::Role::CheckBox
                    && node.label() == Some("Warning")
                    && node.supports_action(egui::accesskit::Action::Click))
                .then_some(*id)
            })
        })
        .ok_or_else(|| "missing warning severity filter node".to_string())?;
    let before_warning = diagnostics
        .render_snapshot()
        .options
        .severity_filter
        .contains(&DiagnosticSeverity::Warning);

    let (_, events) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: warning_filter,
                data: None,
            },
        )],
    )?;

    assert!(events.contains(&DiagnosticsListEvent::FilterChanged));
    let after = diagnostics
        .render_snapshot()
        .options
        .severity_filter
        .contains(&DiagnosticSeverity::Warning);
    assert_ne!(before_warning, after);

    let (_, restored_events) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: warning_filter,
                data: None,
            },
        )],
    )?;
    assert!(restored_events.contains(&DiagnosticsListEvent::FilterChanged));
    assert_eq!(
        before_warning,
        diagnostics
            .render_snapshot()
            .options
            .severity_filter
            .contains(&DiagnosticSeverity::Warning)
    );
    Ok(())
}
