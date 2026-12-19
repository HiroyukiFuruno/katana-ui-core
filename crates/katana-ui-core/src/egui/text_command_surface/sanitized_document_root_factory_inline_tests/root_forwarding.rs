use super::root_event_channels::*;

use super::root_frame_support::*;

use super::search_support::*;

use super::support::*;

use super::*;

#[test]
fn physical_ime_commit_routes_exact_text_once_without_debug_leakage() {
    let text_events = Rc::new(RefCell::new(Vec::new()));
    let mut root = SanitizedDocumentRootFactory::new()
        .retain(input_with_recorders(
            1,
            text_events.clone(),
            Rc::new(RefCell::new(Vec::new())),
        ))
        .expect("retain succeeds");
    let context = egui::Context::default();
    context.enable_accesskit();
    focus_search(&context, &mut root, "検索語 ⭐️");
    let _ = run_search_root_frame(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "かな".to_string(),
            active_range_chars: None,
        })],
    );
    let committed = run_search_root_frame(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit("⭐️".to_string()))],
    )
    .1;
    let mut forwarder = recording_forwarder(false);
    let receipt = committed
        .forward_events_once(&mut forwarder)
        .expect("physical IME event forwards");
    assert_eq!(
        text_events.borrow().as_slice(),
        &[(SanitizedSearchTextOperation::Query, "⭐️".to_string())]
    );
    assert_eq!(
        (
            committed.output.events().event_cardinality(),
            receipt.event_cardinality(),
            forwarder.calls
        ),
        (0, 1, 1)
    );
    assert_ime_forwarding_debug(&committed, &receipt, &forwarder);
    assert_eq!(
        committed.forward_events_once(&mut forwarder),
        Err(SanitizedDocumentRootEventForwardError::AlreadyConsumed)
    );
    assert_eq!(forwarder.calls, 1);
}

#[test]
fn sanitized_physical_search_frame_is_stale_after_newer_same_identity_sync() {
    let text_calls = Rc::new(RefCell::new(0));
    let unit_calls = Rc::new(RefCell::new(0));
    let mut root = SanitizedDocumentRootFactory::new()
        .retain(input_with_rejecting_recorders(
            1,
            text_calls.clone(),
            unit_calls.clone(),
        ))
        .expect("retain succeeds");
    let context = egui::Context::default();
    context.enable_accesskit();
    focus_search(&context, &mut root, "検索語 ⭐️");
    let frame = run_search_root_frame(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "日本語 ⭐️👩‍💻".to_string(),
        ))],
    )
    .1;
    assert_eq!(
        (
            frame.output.events().event_cardinality(),
            frame.search_events.borrow().as_ref().map_or(0, Vec::len)
        ),
        (0, 1)
    );
    assert!(
        root.synchronize(input_with_rejecting_recorders(
            2,
            Rc::new(RefCell::new(0)),
            Rc::new(RefCell::new(0))
        ))
        .expect("newer same-identity synchronization succeeds")
    );
    let mut forwarder = recording_forwarder(false);
    for _ in 0..2 {
        assert_eq!(
            frame.forward_events_once(&mut forwarder),
            Err(SanitizedDocumentRootEventForwardError::StaleFrame)
        );
    }
    assert_eq!(
        (*text_calls.borrow(), *unit_calls.borrow(), forwarder.calls),
        (0, 0, 0)
    );
    assert!(frame.search_events.borrow().is_some());
    assert_debug_omits(&format!("{frame:?}"), &["日本語 ⭐️👩‍💻", "payload"]);
}

fn assert_ime_forwarding_debug(
    committed: &impl std::fmt::Debug,
    receipt: &impl std::fmt::Debug,
    forwarder: &RecordingForwarder,
) {
    for debug in [
        format!("{committed:?}"),
        format!("{receipt:?}"),
        forwarder
            .transport_debug
            .clone()
            .expect("transport debug exists"),
    ] {
        assert_debug_omits(&debug, &["⭐️", "👩‍💻"]);
    }
}

#[path = "root_forwarding/search_forwards_record.rs"]
mod search_forwards_record;
