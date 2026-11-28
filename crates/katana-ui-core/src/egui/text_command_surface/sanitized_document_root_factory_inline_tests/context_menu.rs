#[path = "context_menu/fixture_support.rs"]
mod fixture_support;
#[path = "context_menu/routes.rs"]
mod routes;
use self::fixture_support::*;
use self::routes::*;
use super::command_support::context_menu_node;
use super::root_frame_support::*;
use super::support::*;
use super::*;
#[test]
fn physical_context_pointer_nested_keyboard_and_accesskit_are_one_shot() {
    for route in ["pointer", "nested", "keyboard", "accesskit"] {
        let calls = Rc::new(RefCell::new(0));
        let mut root = context_fixture_root(&calls, route == "nested", true, true, true, false);
        let context = egui::Context::default();
        context.enable_accesskit();
        let (opened_output, opened) = open_context_fixture(&context, &mut root);
        let frame = activate_context_route(&context, &mut root, &opened_output, &opened, route);
        assert_context_activation_once(&frame, &calls, route);
    }
}

#[test]
fn context_menu_failure_matrix_is_strict_and_opaque() {
    let cases = [
        ("disabled", false, true, true, false),
        ("invisible", true, false, true, false),
    ];
    for (name, enabled, visible, capability, reject) in cases {
        let calls = Rc::new(RefCell::new(0));
        let mut root = context_fixture_root(&calls, false, enabled, visible, capability, reject);
        let context = egui::Context::default();
        let (_, frame) = open_context_fixture(&context, &mut root);
        let mut forwarder = RecordingForwarder {
            calls: 0,
            transport_debug: None,
            reject_forwarding: false,
        };
        assert_eq!(
            frame
                .context_menu_events
                .borrow()
                .as_ref()
                .map_or(0, Vec::len),
            0,
            "{name} sanitized event"
        );
        let receipt = frame
            .forward_events_once(&mut forwarder)
            .expect("empty context menu batch forwards");
        assert_eq!(receipt.event_cardinality(), 1, "{name} root event batch");
        assert_eq!(forwarder.calls, 1, "{name} root batch forward");
        assert_eq!(*calls.borrow(), 0, "{name}");
    }
}

#[test]
fn context_menu_missing_and_callback_rejection_fail_at_root_frame() {
    for (capability, reject, expected) in [
        (
            false,
            false,
            SanitizedContextMenuCapabilityRejection::Missing,
        ),
        (
            true,
            true,
            SanitizedContextMenuCapabilityRejection::CallbackRejected,
        ),
    ] {
        let calls = Rc::new(RefCell::new(0));
        let mut root = context_fixture_root(&calls, false, true, true, capability, reject);
        let context = egui::Context::default();
        let (_, opened) = open_context_fixture(&context, &mut root);
        let item_point = press_context_leaf(&context, &mut root, &opened);
        if !capability {
            let result =
                run_root_frame_result(&context, &mut root, vec![pointer_button(item_point, false)]);
            assert!(matches!(
                result,
                Err(SanitizedDocumentRootFactoryError::ContextMenuCapability(value))
                    if value == expected
            ));
            assert_eq!(*calls.borrow(), 0, "missing capability callback");
            continue;
        }
        let frame = match run_root_frame_result(
            &context,
            &mut root,
            vec![pointer_button(item_point, false)],
        ) {
            Ok(frame) => frame,
            Err(error) => panic!("callback rejection should defer to host dispatch: {error:?}"),
        };
        assert_context_callback_rejected(&frame, &calls);
    }
}
