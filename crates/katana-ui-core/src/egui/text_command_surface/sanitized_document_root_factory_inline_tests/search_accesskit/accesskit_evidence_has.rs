use super::*;

#[test]
fn query_ime_leaf_has_individual_raw_input_accesskit_evidence() {
    let (context, mut root, text_events, unit_events) = recorded_search_case();
    let (output, _) = run_search_root_frame(&context, &mut root, Vec::new());
    let bounds = accesskit_bounds(&output, egui::accesskit::Role::TextInput, "検索語 ⭐️");
    let _ = run_search_root_frame(
        &context,
        &mut root,
        vec![pointer_button(bounds.center(), true)],
    );
    let _ = run_search_root_frame(
        &context,
        &mut root,
        vec![pointer_button(bounds.center(), false)],
    );
    let frame = run_search_root_frame(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "日本語 ⭐️👩‍💻".to_string(),
        ))],
    )
    .1;
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    assert_search_leaf_forwarded_once("query IME commit", &frame, &mut forwarder);
    assert_eq!(
        text_events.borrow().as_slice(),
        &[(
            SanitizedSearchTextOperation::Query,
            "日本語 ⭐️👩‍💻".to_string()
        )],
        "query IME commit callback"
    );
    assert!(unit_events.borrow().is_empty(), "query unit callbacks");
}

#[test]
fn replacement_ime_leaf_has_individual_raw_input_accesskit_evidence() {
    let (context, mut root, text_events, unit_events) = recorded_search_case();
    let (output, _) = run_search_root_frame(&context, &mut root, Vec::new());
    let bounds = accesskit_bounds(&output, egui::accesskit::Role::TextInput, "置換 ⭐️");
    let _ = run_search_root_frame(
        &context,
        &mut root,
        vec![pointer_button(bounds.center(), true)],
    );
    let _ = run_search_root_frame(
        &context,
        &mut root,
        vec![pointer_button(bounds.center(), false)],
    );
    let frame = run_search_root_frame(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "日本語 ⭐️👩‍💻".to_string(),
        ))],
    )
    .1;
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    assert_search_leaf_forwarded_once("replacement IME commit", &frame, &mut forwarder);
    assert_eq!(
        text_events.borrow().as_slice(),
        &[(
            SanitizedSearchTextOperation::Replacement,
            "日本語 ⭐️👩‍💻".to_string(),
        )],
        "replacement IME commit callback"
    );
    assert!(
        unit_events.borrow().is_empty(),
        "replacement unit callbacks"
    );
}

#[test]
fn next_leaf_has_individual_raw_input_accesskit_evidence() {
    let (context, mut root, text_events, unit_events) = recorded_search_case();
    let (output, _) = run_search_root_frame(&context, &mut root, Vec::new());
    let bounds = accesskit_bounds(&output, egui::accesskit::Role::TextInput, "検索語 ⭐️");
    let _ = run_search_root_frame(
        &context,
        &mut root,
        vec![pointer_button(bounds.center(), true)],
    );
    let _ = run_search_root_frame(
        &context,
        &mut root,
        vec![pointer_button(bounds.center(), false)],
    );
    let frame = run_search_root_frame(&context, &mut root, vec![key_press(egui::Key::ArrowDown)]).1;
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    assert_search_leaf_forwarded_once("next", &frame, &mut forwarder);
    assert!(text_events.borrow().is_empty(), "next text callbacks");
    assert_eq!(
        unit_events.borrow().as_slice(),
        &[SanitizedSearchUnitOperation::Next],
        "next callback"
    );
}

#[test]
fn previous_leaf_has_individual_raw_input_accesskit_evidence() {
    let (context, mut root, text_events, unit_events) = recorded_search_case();
    let (output, _) = run_search_root_frame(&context, &mut root, Vec::new());
    let bounds = accesskit_bounds(&output, egui::accesskit::Role::TextInput, "検索語 ⭐️");
    let _ = run_search_root_frame(
        &context,
        &mut root,
        vec![pointer_button(bounds.center(), true)],
    );
    let _ = run_search_root_frame(
        &context,
        &mut root,
        vec![pointer_button(bounds.center(), false)],
    );
    let frame = run_search_root_frame(&context, &mut root, vec![key_press(egui::Key::ArrowUp)]).1;
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    assert_search_leaf_forwarded_once("previous", &frame, &mut forwarder);
    assert!(text_events.borrow().is_empty(), "previous text callbacks");
    assert_eq!(
        unit_events.borrow().as_slice(),
        &[SanitizedSearchUnitOperation::Previous],
        "previous callback"
    );
}
