#[test]
fn coverage_floating_stale_frame_never_invokes_the_callback() {
    let stale_calls = Rc::new(RefCell::new(0));
    let mut stale_root = coverage_floating_failure_root(&stale_calls, true, true, true, false);
    let stale_context = egui::Context::default();
    let (_, stale_selected) = select_floating_surface(&stale_context, &mut stale_root);
    let stale_action = stale_selected
        .floating_action_rects()
        .first()
        .copied()
        .expect("stale action bounds");
    let stale_point = coverage_floating_action_center(stale_action);
    let _ = run_root_frame_events(
        &stale_context,
        &mut stale_root,
        vec![pointer_button(stale_point, true)],
    );
    let stale_frame = run_root_frame_events(
        &stale_context,
        &mut stale_root,
        vec![pointer_button(stale_point, false)],
    )
    .1;
    assert!(
        stale_root
            .synchronize(floating_command_input(
                2,
                Rc::new(RefCell::new(0)),
                true,
                true,
                true,
                false,
            ))
            .expect("newer same-identity projection synchronizes")
    );
    let mut stale_forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
    };
    assert_eq!(
        stale_frame.forward_events_once(&mut stale_forwarder),
        Err(SanitizedDocumentRootEventForwardError::StaleFrame)
    );
    assert_eq!(*stale_calls.borrow(), 0);
    assert_eq!(stale_forwarder.calls, 0);
    assert_eq!(
        stale_frame.forward_events_once(&mut stale_forwarder),
        Err(SanitizedDocumentRootEventForwardError::StaleFrame)
    );
}

fn coverage_assert_disabled_floating_events(
    disabled_frame: &super::SanitizedDocumentRootFrame,
    name: &str,
    calls: &Rc<RefCell<usize>>,
) {
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
    };
    let receipt = disabled_frame
        .forward_events_once(&mut forwarder)
        .expect("disabled event batch forwards empty");
    assert_eq!(
        disabled_frame.output.events().event_cardinality(),
        0,
        "{name}: disabled floating action produces no root events"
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

#[path = "floating_failure_tests/floating_coverage_failure.rs"]
mod floating_coverage_failure;
use floating_coverage_failure::{coverage_floating_action_center, coverage_floating_failure_root};
