use super::command_support::input_with_one_tab;

use super::root_frame_support::*;

use super::support::*;

use super::*;

#[test]
fn accesskit_click_from_previous_frame_button_update_emits_one_close_intent() {
    let factory = SanitizedDocumentRootFactory::new();
    let mut root = factory.retain(input_with_tabs(1)).expect("retain succeeds");
    let context = egui::Context::default();
    context.enable_accesskit();

    let (first_output, first_frame) = run_root_frame_events(&context, &mut root, Vec::new());
    let close_node = previous_close_node(first_output);

    let (accesskit_output, accesskit_frame) = run_root_frame_events(
        &context,
        &mut root,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: close_node,
                data: None,
            },
        )],
    );
    assert_eq!(accesskit_frame.tab_activation_event_count(), 0);
    assert_eq!(accesskit_frame.tab_close_request_event_count(), 1);
    assert_eq!(accesskit_frame.tab_closed_event_count(), 1);
    assert!(
        accesskit_frame
            .tab_close_rects()
            .iter()
            .any(|(id, rect)| id == "sanitized-tab-0-1" && rect.width() > 0.0)
    );

    assert_ax_close_forwarding(&accesskit_frame);
    assert!(accesskit_output.platform_output.accesskit_update.is_some());
    drop(first_frame);
}

fn previous_close_node(first_output: egui::FullOutput) -> egui::accesskit::NodeId {
    let update = first_output
        .platform_output
        .accesskit_update
        .expect("first frame emits AccessKit update");
    let (close_node, close_node_count) = update
        .nodes
        .iter()
        .filter(|(_, node)| {
            node.role() == egui::accesskit::Role::Button && node.label() == Some("次の文書を閉じる")
        })
        .map(|(node_id, _)| (*node_id, 1usize))
        .fold((None, 0usize), |(_, count), (node_id, _)| {
            (Some(node_id), count + 1)
        });
    assert_eq!(
        close_node_count, 1,
        "the supplied close label must identify one button"
    );
    close_node.expect("close button node exists")
}

fn assert_ax_close_forwarding(accesskit_frame: &super::SanitizedDocumentRootFrame) {
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    let receipt = accesskit_frame
        .forward_events_once(&mut forwarder)
        .expect("AccessKit close forwarding succeeds");
    assert_eq!(receipt.event_cardinality(), 1);
    assert_eq!(forwarder.calls, 1);
    assert_eq!(
        accesskit_frame.forward_events_once(&mut forwarder),
        Err(SanitizedDocumentRootEventForwardError::AlreadyConsumed)
    );
    assert_eq!(forwarder.calls, 1);

    let frame_debug = format!("{accesskit_frame:?}");
    for forbidden in ["次の文書", "sanitized-tab-0-1"] {
        assert!(!frame_debug.contains(forbidden));
    }
    let transport_debug = forwarder
        .transport_debug
        .as_deref()
        .expect("transport debug exists");
    for forbidden in ["次の文書", "sanitized-tab-0-1", "opaque payload"] {
        assert!(!transport_debug.contains(forbidden));
    }
    assert!(transport_debug.contains("<opaque>"));
}

#[path = "tab_close_pointer/close_assert_opaque.rs"]
mod close_assert_opaque;
