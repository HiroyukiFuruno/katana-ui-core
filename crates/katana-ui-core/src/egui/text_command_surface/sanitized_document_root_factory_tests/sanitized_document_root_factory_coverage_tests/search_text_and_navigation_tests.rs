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

    let query_frame =
        coverage_focus_and_commit_search(&context, &mut root, "検索語 ⭐️", "日本語 ⭐️👩‍💻");
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
    };
    query_frame
        .forward_events_once(&mut forwarder)
        .expect("query forwards");

    let replacement_frame =
        coverage_focus_and_commit_search(&context, &mut root, "置換 ⭐️", "置換後 ⭐️👩‍💻");
    replacement_frame
        .forward_events_once(&mut forwarder)
        .expect("replacement forwards");

    coverage_replace_operations(&context, &mut root, &mut forwarder, &text_events);

    coverage_assert_search_text_sequence(text_events.borrow().as_slice());

    coverage_assert_search_arrow_navigation(&factory, &context, &mut forwarder);
}

fn coverage_replace_operations(
    context: &egui::Context,
    root: &mut super::SanitizedDocumentRoot,
    forwarder: &mut RecordingForwarder,
    text_events: &SearchTextEvents,
) {
    for (label, operation) in [
        ("置換 ⭐️", SanitizedSearchTextOperation::Replace),
        ("すべて置換 ⭐️", SanitizedSearchTextOperation::ReplaceAll),
    ] {
        let (output, _) = run_search_root_frame(context, root, Vec::new());
        let (node, _) = accesskit_button(&output, label);
        let frame = run_search_root_frame(
            context,
            root,
            vec![egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Click,
                    target_tree: egui::accesskit::TreeId::ROOT,
                    target_node: node,
                    data: None,
                },
            )],
        )
        .1;
        frame
            .forward_events_once(forwarder)
            .expect("replace operation forwards");
        assert!(text_events.borrow().iter().any(|(actual, value)| {
            *actual == operation && value == "置換後 ⭐️👩‍💻"
        }));
    }
}

fn coverage_focus_and_commit_search(
    context: &egui::Context,
    root: &mut super::SanitizedDocumentRoot,
    label: &str,
    value: &str,
) -> super::SanitizedDocumentRootFrame {
    let (output, _) = run_search_root_frame(context, root, Vec::new());
    let point = accesskit_bounds(&output, egui::accesskit::Role::TextInput, label).center();
    coverage_click_search_point(context, root, point);
    run_search_root_frame(
        context,
        root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit(value.to_string()))],
    )
    .1
}

fn coverage_assert_search_text_sequence(actual: &[(SanitizedSearchTextOperation, String)]) {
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

fn coverage_assert_search_arrow_navigation(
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
    let (output, _) = run_search_root_frame(context, &mut next_root, Vec::new());
    let query = accesskit_bounds(&output, egui::accesskit::Role::TextInput, "検索語 ⭐️").center();
    coverage_click_search_point(context, &mut next_root, query);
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
