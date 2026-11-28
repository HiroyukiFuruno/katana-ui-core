use super::*;

pub(super) fn floating_failure_root(
    calls: &Rc<RefCell<usize>>,
    enabled: bool,
    visible: bool,
    capability: bool,
    reject: bool,
) -> super::super::SanitizedDocumentRoot {
    SanitizedDocumentRootFactory::new()
        .retain(floating_command_input(
            1,
            calls.clone(),
            enabled,
            visible,
            capability,
            reject,
        ))
        .expect("retain succeeds")
}

pub(super) fn assert_disabled_floating_events(
    disabled_frame: &super::super::SanitizedDocumentRootFrame,
    name: &str,
    calls: &Rc<RefCell<usize>>,
) {
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    let receipt = disabled_frame
        .forward_events_once(&mut forwarder)
        .expect("disabled event batch forwards empty");
    assert_eq!(
        disabled_frame.output.events().event_cardinality(),
        0,
        "{name}: the floating overlay retains text focus"
    );
    assert!(disabled_frame.output.evidence_text.events.is_empty());
    assert_eq!(
        disabled_frame
            .output
            .floating
            .as_ref()
            .map_or(0, |value| value.events.len()),
        0
    );
    assert_eq!(receipt.event_cardinality(), 0);
    assert_eq!(forwarder.calls, 1);
    assert_eq!(*calls.borrow(), 0);
    assert_eq!(
        disabled_frame.forward_events_once(&mut forwarder),
        Err(SanitizedDocumentRootEventForwardError::AlreadyConsumed)
    );
}

pub(super) fn floating_action_center(action: crate::render_model::UiRect) -> egui::Pos2 {
    egui::pos2(
        action.x as f32 + action.width as f32 / 2.0,
        action.y as f32 + action.height as f32 / 2.0,
    )
}
