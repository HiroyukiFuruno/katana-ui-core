use super::*;

pub(super) fn accesskit_scroll(
    target_node: egui::accesskit::NodeId,
    action: egui::accesskit::Action,
) -> Vec<egui::Event> {
    vec![egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            action,
            target_tree: egui::accesskit::TreeId::ROOT,
            target_node,
            data: None,
        },
    )]
}

#[test]
fn accesskit_click_returns_generic_selection_event() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-accesskit")
        .map_err(|error| error.to_string())?;
    let mut diagnostics = diagnostics();
    let (output, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let target = output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(id, node)| {
                (node.role() == egui::accesskit::Role::ListItem).then_some(*id)
            })
        })
        .ok_or_else(|| "diagnostic item AccessKit node".to_string())?;
    let (_, events) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: target,
                data: None,
            },
        )],
    )?;
    assert!(matches!(
        events.as_slice(),
        [DiagnosticsListEvent::DiagnosticSelected { .. }]
    ));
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
    assert!(matches!(
        navigated.as_slice(),
        [DiagnosticsListEvent::NavigateRequested { .. }]
    ));
    Ok(())
}

#[test]
fn accesskit_scroll_up_updates_scroll_position() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-scroll-up")
        .map_err(|error| error.to_string())?;
    let mut diagnostics = many_diagnostics();

    let (initial, _) = frame_at_pointer(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let list_nodes = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|update| {
            update
                .nodes
                .iter()
                .filter_map(|(id, node)| {
                    (node.role() == egui::accesskit::Role::List
                        && node.supports_action(egui::accesskit::Action::ScrollDown)
                        && node.supports_action(egui::accesskit::Action::ScrollUp))
                    .then_some(*id)
                })
                .collect::<Vec<_>>()
        })
        .ok_or_else(|| "missing diagnostics list accesskit node".to_string())?;
    let list_node = list_nodes
        .first()
        .copied()
        .ok_or_else(|| "missing diagnostics list accesskit node".to_string())?;

    let (wheel_output, events_down) = frame_at_pointer(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -1.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        }],
    )?;
    assert!(events_down.is_empty());
    assert!(adapter.scroll_y() > 0.0);
    let list_node = wheel_output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(id, node)| {
                (node.role() == egui::accesskit::Role::List
                    && node.supports_action(egui::accesskit::Action::ScrollDown)
                    && node.supports_action(egui::accesskit::Action::ScrollUp))
                .then_some(*id)
            })
        })
        .unwrap_or(list_node);
    let before_up = adapter.scroll_y();
    let (_after_output, events_up) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::ScrollUp,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: list_node,
                data: None,
            },
        )],
    )?;
    assert!(events_up.is_empty());
    assert!(adapter.scroll_y() < before_up);
    Ok(())
}
