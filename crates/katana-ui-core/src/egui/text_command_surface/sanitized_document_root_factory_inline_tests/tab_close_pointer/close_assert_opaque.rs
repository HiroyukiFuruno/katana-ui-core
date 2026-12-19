use super::*;

#[test]
fn raw_input_close_emits_one_opaque_intent_and_waits_for_next_projection() {
    let factory = SanitizedDocumentRootFactory::new();
    let mut root = factory.retain(input_with_tabs(1)).expect("retain succeeds");
    let context = egui::Context::default();

    let (_, first) = run_root_frame_events(&context, &mut root, Vec::new());
    let (select_target, close_target) = close_pointer_targets(&first);

    let mut root_only_forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    let root_only_receipt = first
        .forward_events_once(&mut root_only_forwarder)
        .expect("root-only forwarding succeeds");

    let _ = run_root_frame(&context, &mut root, pointer_button(select_target, true));
    let selected = run_root_frame(&context, &mut root, pointer_button(select_target, false));
    let mut select_forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    let select_receipt = selected
        .forward_events_once(&mut select_forwarder)
        .expect("select forwarding succeeds");

    let _ = run_root_frame(&context, &mut root, pointer_button(close_target, true));
    let close_frame = run_root_frame(&context, &mut root, pointer_button(close_target, false));
    assert_eq!(close_frame.tab_closed_event_count(), 1);
    let mut close_forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    let close_receipt = close_frame
        .forward_events_once(&mut close_forwarder)
        .expect("close forwarding succeeds");

    assert_eq!(root_only_forwarder.calls, 1);
    assert_eq!(select_forwarder.calls, 1);
    assert_eq!(close_forwarder.calls, 1);
    assert_distinct_close_receipts(&root_only_receipt, &select_receipt, &close_receipt);

    assert_close_receipt_opaque(&close_receipt, &close_forwarder);

    assert_host_projection_controls_close(&context, &mut root, &close_frame, &mut close_forwarder);
}

pub(super) fn assert_distinct_close_receipts(
    root_only_receipt: &crate::egui::text_command_surface::SanitizedDocumentRootEventForwardingReceipt,
    select_receipt: &crate::egui::text_command_surface::SanitizedDocumentRootEventForwardingReceipt,
    close_receipt: &crate::egui::text_command_surface::SanitizedDocumentRootEventForwardingReceipt,
) {
    assert_ne!(
        root_only_receipt.event_batch_fingerprint(),
        select_receipt.event_batch_fingerprint()
    );
    assert_ne!(
        select_receipt.event_batch_fingerprint(),
        close_receipt.event_batch_fingerprint()
    );
    assert_ne!(
        root_only_receipt.correlation_fingerprint(),
        select_receipt.correlation_fingerprint()
    );
    assert_ne!(
        select_receipt.correlation_fingerprint(),
        close_receipt.correlation_fingerprint()
    );
    assert_eq!(close_receipt.event_cardinality(), 1);
}

pub(super) fn assert_close_receipt_opaque(
    close_receipt: &impl std::fmt::Debug,
    close_forwarder: &RecordingForwarder,
) {
    let close_debug = format!("{close_receipt:?}");
    for forbidden in ["次の文書", "sanitized-tab-0-1", "opaque payload"] {
        assert!(!close_debug.contains(forbidden));
    }
    let transport_debug = close_forwarder
        .transport_debug
        .as_deref()
        .expect("close transport debug exists");
    for forbidden in ["次の文書", "sanitized-tab-0-1", "opaque payload"] {
        assert!(!transport_debug.contains(forbidden));
    }
}

pub(super) fn assert_host_projection_controls_close(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    close_frame: &super::super::SanitizedDocumentRootFrame,
    close_forwarder: &mut RecordingForwarder,
) {
    let retained = run_root_frame(
        context,
        root,
        egui::Event::PointerMoved(egui::Pos2::new(0.0, 0.0)),
    );
    assert!(
        retained
            .tab_close_rects()
            .iter()
            .any(|(id, rect)| id == "sanitized-tab-0-1" && rect.width() > 0.0)
    );
    assert_eq!(
        close_frame.forward_events_once(close_forwarder),
        Err(SanitizedDocumentRootEventForwardError::AlreadyConsumed)
    );
    assert_eq!(close_forwarder.calls, 1);

    root.synchronize(input_with_one_tab(2))
        .expect("new projection synchronizes");
    let synchronized = run_root_frame(
        context,
        root,
        egui::Event::PointerMoved(egui::Pos2::new(0.0, 0.0)),
    );
    assert!(synchronized.tab_close_rects().is_empty());
}

pub(super) fn close_pointer_targets(
    first: &super::super::SanitizedDocumentRootFrame,
) -> (egui::Pos2, egui::Pos2) {
    let select_target = first
        .tab_rects()
        .iter()
        .find(|(id, rect)| id == "sanitized-tab-0-1" && rect.width() > 0.0)
        .map(|(_, rect)| rect.center())
        .expect("tab response exists");
    let close_target = first
        .tab_close_rects()
        .iter()
        .find(|(id, rect)| id == "sanitized-tab-0-1" && rect.width() > 0.0)
        .map(|(_, rect)| rect.center())
        .expect("close response exists");

    (select_target, close_target)
}
