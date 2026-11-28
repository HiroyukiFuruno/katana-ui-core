use super::root_frame_support::*;
use super::search_support::*;
use super::search_support_tail::*;
use super::support::*;
use super::*;

#[test]
fn physical_raw_input_routes_text_replace_and_navigation_operations() {
    let text_events = Rc::new(RefCell::new(Vec::new()));
    let unit_events = Rc::new(RefCell::new(Vec::new()));
    let factory = SanitizedDocumentRootFactory::new();
    let mut root = factory
        .retain(input_with_recorders(
            1,
            text_events.clone(),
            unit_events.clone(),
        ))
        .expect("retain succeeds");
    let context = egui::Context::default();
    context.enable_accesskit();

    let query_frame = focus_and_commit_search(&context, &mut root, "検索語 ⭐️", "日本語 ⭐️👩‍💻");
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    query_frame
        .forward_events_once(&mut forwarder)
        .expect("query forwards");

    let replacement_frame = focus_and_commit_search(&context, &mut root, "置換 ⭐️", "置換後 ⭐️👩‍💻");
    replacement_frame
        .forward_events_once(&mut forwarder)
        .expect("replacement forwards");

    for (label, operation) in [
        ("置換 ⭐️", SanitizedSearchTextOperation::Replace),
        ("すべて置換 ⭐️", SanitizedSearchTextOperation::ReplaceAll),
    ] {
        let (output, _) = run_search_root_frame(&context, &mut root, Vec::new());
        let (node, _) = accesskit_button(&output, label);
        let frame = run_search_root_frame(&context, &mut root, vec![accesskit_click(node)]).1;
        frame
            .forward_events_once(&mut forwarder)
            .expect("replace operation forwards");
        assert!(text_events.borrow().iter().any(|(actual, value)| {
            *actual == operation && value == "置換後 ⭐️👩‍💻"
        }));
    }

    assert_search_text_sequence(text_events.borrow().as_slice());

    assert_search_arrow_navigation(&factory, &context, &mut forwarder);
}

fn focus_raw_search(context: &egui::Context, root: &mut super::SanitizedDocumentRoot, label: &str) {
    let (output, _) = run_search_root_frame(context, root, Vec::new());
    let point = accesskit_bounds(&output, egui::accesskit::Role::TextInput, label).center();
    let _ = run_search_root_frame(context, root, vec![pointer_button(point, true)]);
    let _ = run_search_root_frame(context, root, vec![pointer_button(point, false)]);
}

fn focus_and_commit_search(
    context: &egui::Context,
    root: &mut super::SanitizedDocumentRoot,
    label: &str,
    value: &str,
) -> super::SanitizedDocumentRootFrame {
    focus_raw_search(context, root, label);
    run_search_root_frame(
        context,
        root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit(value.to_string()))],
    )
    .1
}

fn assert_search_text_sequence(actual: &[(SanitizedSearchTextOperation, String)]) {
    assert_eq!(
        actual,
        &[
            (
                SanitizedSearchTextOperation::Query,
                "日本語 ⭐️👩‍💻".to_string()
            ),
            (
                SanitizedSearchTextOperation::Replacement,
                "置換後 ⭐️👩‍💻".to_string(),
            ),
            (
                SanitizedSearchTextOperation::Replace,
                "置換後 ⭐️👩‍💻".to_string(),
            ),
            (
                SanitizedSearchTextOperation::ReplaceAll,
                "置換後 ⭐️👩‍💻".to_string(),
            ),
        ]
    );
}

fn assert_search_arrow_navigation(
    factory: &SanitizedDocumentRootFactory,
    context: &egui::Context,
    forwarder: &mut RecordingForwarder,
) {
    let unit_events = Rc::new(RefCell::new(Vec::new()));
    let mut next_root = factory
        .retain(input_with_recorders(
            1,
            Rc::new(RefCell::new(Vec::new())),
            unit_events.clone(),
        ))
        .expect("retain succeeds");
    focus_raw_search(context, &mut next_root, "検索語 ⭐️");
    let frame = run_search_root_frame(
        context,
        &mut next_root,
        vec![key_press(egui::Key::ArrowDown)],
    )
    .1;
    frame
        .forward_events_once(forwarder)
        .expect("next navigation forwards");
    assert_eq!(
        unit_events.borrow().as_slice(),
        &[SanitizedSearchUnitOperation::Next]
    );
    let frame =
        run_search_root_frame(context, &mut next_root, vec![key_press(egui::Key::ArrowUp)]).1;
    frame
        .forward_events_once(forwarder)
        .expect("previous navigation forwards");
    assert_eq!(
        unit_events.borrow().as_slice(),
        &[
            SanitizedSearchUnitOperation::Next,
            SanitizedSearchUnitOperation::Previous,
        ]
    );
}
