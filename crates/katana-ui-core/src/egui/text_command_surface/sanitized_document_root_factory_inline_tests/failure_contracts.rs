#[path = "failure_contracts/support.rs"]
mod failure_support;

use self::failure_support::*;

use super::command_support::floating_command_input;

use super::root_frame_support::*;

use super::support::*;

use super::*;

#[test]
fn floating_callback_rejection_is_opaque_and_consumed() {
    let rejection_calls = Rc::new(RefCell::new(0));
    let mut rejection_root = floating_failure_root(&rejection_calls, true, true, true, true);
    let rejection_context = egui::Context::default();
    let (_, rejection_selected) = select_floating_surface(&rejection_context, &mut rejection_root);
    let rejection_action = rejection_selected
        .floating_action_rects()
        .first()
        .copied()
        .expect("rejecting action bounds");
    let rejection_point = floating_action_center(rejection_action);
    let _ = run_root_frame_events(
        &rejection_context,
        &mut rejection_root,
        vec![pointer_button(rejection_point, true)],
    );
    let rejection_frame = run_root_frame_events(
        &rejection_context,
        &mut rejection_root,
        vec![pointer_button(rejection_point, false)],
    )
    .1;
    let mut rejection_forwarder = RetainingForwarder {
        calls: 0,
        transport_debug: None,
        transport: None,
    };
    assert!(
        rejection_frame
            .forward_events_once(&mut rejection_forwarder)
            .is_ok()
    );
    assert_eq!(*rejection_calls.borrow(), 0);
    assert_eq!(rejection_forwarder.calls, 1);
    assert_eq!(
        rejection_forwarder.dispatch_root_once(),
        Err(SanitizedDocumentRootEventDispatchError::OpaqueHostEffect)
    );
    assert_eq!(*rejection_calls.borrow(), 1);
    assert_eq!(
        rejection_forwarder.dispatch_root_once(),
        Err(SanitizedDocumentRootEventDispatchError::AlreadyConsumed)
    );
    assert_eq!(
        rejection_frame.forward_events_once(&mut rejection_forwarder),
        Err(SanitizedDocumentRootEventForwardError::AlreadyConsumed)
    );
}

#[test]
fn floating_stale_frame_never_invokes_the_callback() {
    let stale_calls = Rc::new(RefCell::new(0));
    let mut stale_root = floating_failure_root(&stale_calls, true, true, true, false);
    let stale_context = egui::Context::default();
    let (_, stale_selected) = select_floating_surface(&stale_context, &mut stale_root);
    let stale_action = stale_selected
        .floating_action_rects()
        .first()
        .copied()
        .expect("stale action bounds");
    let stale_point = floating_action_center(stale_action);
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
        reject_forwarding: false,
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

#[path = "failure_contracts/floating.rs"]
mod floating;
use floating::pointer_button;
