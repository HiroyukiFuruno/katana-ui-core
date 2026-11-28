#[test]
fn raw_input_close_emits_one_opaque_intent_and_waits_for_next_projection() {
    let factory = SanitizedDocumentRootFactory::new();
    let mut root = factory.retain(input_with_tabs(1)).expect("retain succeeds");
    let context = egui::Context::default();

    let first = coverage_initial_close_frame(&context, &mut root);
    let (select_target, close_target) = coverage_close_pointer_targets(&first);

    let mut root_only_forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
    };
    let root_only_receipt = first
        .forward_events_once(&mut root_only_forwarder)
        .expect("root-only forwarding succeeds");

    let _ = run_root_frame(&context, &mut root, pointer_button(select_target, true));
    let selected = run_root_frame(&context, &mut root, pointer_button(select_target, false));
    let mut select_forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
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
    };
    let close_receipt = close_frame
        .forward_events_once(&mut close_forwarder)
        .expect("close forwarding succeeds");

    assert_eq!(root_only_forwarder.calls, 1);
    assert_eq!(select_forwarder.calls, 1);
    assert_eq!(close_forwarder.calls, 1);
    coverage_assert_distinct_close_receipts(&root_only_receipt, &select_receipt, &close_receipt);

    coverage_assert_close_receipt_opaque(&close_receipt, &close_forwarder);

    coverage_assert_projection_controls_close(
        &context,
        &mut root,
        &close_frame,
        &mut close_forwarder,
    );
}

#[test]
fn accesskit_click_from_previous_frame_button_update_emits_one_close_intent() {
    let factory = SanitizedDocumentRootFactory::new();
    let mut root = factory.retain(input_with_tabs(1)).expect("retain succeeds");
    let context = egui::Context::default();
    context.enable_accesskit();

    let (first_output, first_frame) = run_root_frame_events(&context, &mut root, Vec::new());
    let close_node = coverage_previous_close_node(first_output);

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

    coverage_assert_ax_close_forwarding(&accesskit_frame);
    assert!(accesskit_output.platform_output.accesskit_update.is_some());
    drop(first_frame);
}

fn coverage_initial_close_frame(
    context: &egui::Context,
    root: &mut super::SanitizedDocumentRoot,
) -> super::SanitizedDocumentRootFrame {
    let mut first = None;
    crate::egui::run_ui_discard(
        context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                first = Some(root.show(ui).expect("root show succeeds"));
            });
        },
    );
    first.expect("first frame exists")
}

fn coverage_previous_close_node(first_output: egui::FullOutput) -> egui::accesskit::NodeId {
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

fn coverage_assert_distinct_close_receipts(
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

fn coverage_assert_close_receipt_opaque(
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

fn coverage_assert_projection_controls_close(
    context: &egui::Context,
    root: &mut super::SanitizedDocumentRoot,
    close_frame: &super::SanitizedDocumentRootFrame,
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

fn coverage_close_pointer_targets(
    first: &super::SanitizedDocumentRootFrame,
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

fn coverage_assert_ax_close_forwarding(accesskit_frame: &super::SanitizedDocumentRootFrame) {
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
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
