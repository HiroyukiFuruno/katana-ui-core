use super::*;

const FLOATING_FOCUS_STEP_LIMIT: usize = 8;
pub(super) fn focus_floating_keyboard(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
) {
    let mut focused = None;
    for _ in 0..FLOATING_FOCUS_STEP_LIMIT {
        let _ = run_root_frame_events(context, root, vec![key_press(egui::Key::Tab)]);
        let candidate =
            run_root_frame_events(context, root, vec![key_press(egui::Key::ArrowRight)]).1;
        assert_eq!(
            candidate
                .command_events
                .borrow()
                .as_ref()
                .map_or(0, Vec::len),
            0,
            "focus movement must not activate a command"
        );
        if candidate
            .output
            .floating
            .as_ref()
            .and_then(|value| value.record.as_ref())
            .and_then(|value| value.toolbar.focused_action_id.as_ref())
            .is_some()
        {
            focused = Some(candidate);
            break;
        }
    }
    assert!(
        focused.is_some(),
        "raw keyboard input must focus floating action"
    );
}

pub(super) fn assert_floating_opaque_debug(
    activated: &impl std::fmt::Debug,
    receipt: &impl std::fmt::Debug,
    forwarder: &RecordingForwarder,
    target_secret: &str,
) {
    for forbidden in [
        target_secret,
        "浮遊操作 日本語",
        "太字 日本語",
        "panel_bounds",
        "actions",
    ] {
        assert!(!format!("{activated:?}").contains(forbidden));
        assert!(!format!("{receipt:?}").contains(forbidden));
        assert!(
            !forwarder
                .transport_debug
                .as_deref()
                .expect("transport debug")
                .contains(forbidden)
        );
    }
}

pub(super) fn floating_accesskit_node(
    output: &egui::FullOutput,
    selected: &super::super::SanitizedDocumentRootFrame,
) -> egui::accesskit::NodeId {
    let floating = selected
        .output
        .floating
        .as_ref()
        .and_then(|value| value.record.as_ref())
        .expect("selection opens floating");
    let action_bounds = floating
        .toolbar
        .actions
        .first()
        .expect("floating action record")
        .bounds;
    let (node, _) = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("current AccessKit snapshot")
        .nodes
        .iter()
        .find_map(|(node_id, node)| {
            let bounds = node.bounds()?;
            let matches_action = node.role() == egui::accesskit::Role::Button
                && bounds.x0 as i32 == action_bounds.x
                && bounds.y0 as i32 == action_bounds.y
                && bounds.x1 as i32 == action_bounds.x.saturating_add_unsigned(action_bounds.width)
                && bounds.y1 as i32
                    == action_bounds
                        .y
                        .saturating_add_unsigned(action_bounds.height);
            matches_action.then_some((*node_id, bounds))
        })
        .expect("floating action node from current snapshot");
    node
}

pub(super) fn assert_keyboard_activation(
    activated: &super::super::SanitizedDocumentRootFrame,
    floating_calls: &Rc<RefCell<usize>>,
    top_calls: &Rc<RefCell<usize>>,
) {
    assert_eq!(activated.output.events().event_cardinality(), 0);
    let command_event_count = activated
        .command_events
        .borrow()
        .as_ref()
        .map_or(0, Vec::len);
    let floating_event_debug = activated
        .output
        .floating
        .as_ref()
        .map(|value| format!("{:?}", value.events));
    assert_eq!(
        command_event_count, 1,
        "command_event_count={command_event_count} floating_events={floating_event_debug:?}"
    );
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    let receipt = activated
        .forward_events_once(&mut forwarder)
        .expect("floating keyboard activation forwards");
    assert_eq!(*floating_calls.borrow(), 1);
    assert_eq!(*top_calls.borrow(), 0);
    assert_eq!(forwarder.calls, 1);
    assert_eq!(receipt.event_cardinality(), 1);
    assert_eq!(
        activated.forward_events_once(&mut forwarder),
        Err(SanitizedDocumentRootEventForwardError::AlreadyConsumed)
    );
    assert_eq!(forwarder.calls, 1);
    assert_floating_opaque_debug(
        &activated,
        &receipt,
        &forwarder,
        "floating-keyboard-target-secret",
    );
}
