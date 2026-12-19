use super::*;

pub(super) fn assert_reveal_and_reset(
    context: &egui::Context,
    adapter: &mut EguiDiagnosticsListAdapter,
    diagnostics: &mut DiagnosticsList,
    stale_item: egui::accesskit::NodeId,
    scroll_target: egui::accesskit::NodeId,
) -> Result<(), String> {
    let (_, revealed_events) = frame_at_pointer(
        context,
        adapter,
        diagnostics,
        vec![egui::Event::Key {
            key: egui::Key::F8,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    )?;
    assert!(revealed_events.iter().any(|event| matches!(
        event,
        DiagnosticsListEvent::DiagnosticSelected { id } if id.as_str() == "item-0"
    )));
    assert_eq!(adapter.scroll_y(), 0.0);
    let (_, second_scroll_events) = frame_at_pointer(
        context,
        adapter,
        diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::ScrollDown,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: scroll_target,
                data: None,
            },
        )],
    )?;
    assert!(second_scroll_events.is_empty());
    assert!(adapter.scroll_y() > 0.0);
    let (_, reset_events) = frame_at_pointer(
        context,
        adapter,
        diagnostics,
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 10_000.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        }],
    )?;
    assert!(reset_events.is_empty());
    assert_eq!(adapter.scroll_y(), 0.0);
    let (_, focus_events) = frame_at_pointer(
        context,
        adapter,
        diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: stale_item,
                data: None,
            },
        )],
    )?;
    assert!(matches!(
        focus_events.as_slice(),
        [DiagnosticsListEvent::DiagnosticSelected { id }] if id.as_str() == "item-0"
    ));
    Ok(())
}
