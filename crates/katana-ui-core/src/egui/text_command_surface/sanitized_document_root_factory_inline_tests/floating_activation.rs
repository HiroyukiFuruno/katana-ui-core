#[path = "floating_activation/checks.rs"]
mod checks;
#[path = "floating_activation/fixtures.rs"]
mod fixtures;
use self::checks::*;
use self::fixtures::*;
use super::command_support::command_input_with_callbacks;
use super::root_frame_support::*;
use super::search_support_tail::accesskit_click;
use super::support::*;
use super::*;
#[test]
fn physical_floating_keyboard_activation_routes_only_to_floating_target_once() {
    let top_calls = Rc::new(RefCell::new(0));
    let floating_calls = Rc::new(RefCell::new(0));
    let mut root = keyboard_floating_root(&top_calls, &floating_calls);
    let context = egui::Context::default();
    let (_, selected) = select_floating_surface(&context, &mut root);
    assert!(
        selected
            .output
            .floating
            .as_ref()
            .and_then(|value| value.record.as_ref())
            .is_some()
    );
    assert_eq!(
        selected
            .command_events
            .borrow()
            .as_ref()
            .map_or(0, Vec::len),
        0,
        "selection release must not activate floating command"
    );

    focus_floating_keyboard(&context, &mut root);

    let activated = run_root_frame_events(&context, &mut root, vec![key_press(egui::Key::Enter)]).1;
    assert_keyboard_activation(&activated, &floating_calls, &top_calls);
}
#[test]
fn physical_floating_accesskit_snapshot_click_routes_one_opaque_target() {
    let calls = Rc::new(RefCell::new(0));
    let mut root = accesskit_floating_root(&calls);
    let context = egui::Context::default();
    context.enable_accesskit();
    let (output, selected) = select_floating_surface(&context, &mut root);
    let node = floating_accesskit_node(&output, &selected);

    let (_, activated) = run_root_frame_events(&context, &mut root, vec![accesskit_click(node)]);
    assert_eq!(activated.output.events().event_cardinality(), 0);
    assert_eq!(
        activated
            .command_events
            .borrow()
            .as_ref()
            .map_or(0, Vec::len),
        1
    );
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    let receipt = activated
        .forward_events_once(&mut forwarder)
        .expect("AccessKit floating activation forwards");
    assert_eq!(*calls.borrow(), 1);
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
        "floating-accesskit-target-secret",
    );
}
