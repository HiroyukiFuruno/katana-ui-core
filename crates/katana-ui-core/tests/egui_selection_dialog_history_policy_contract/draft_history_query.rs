use super::*;

#[test]
fn history_arrows_keep_query_focus_and_restore_exact_draft_once() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    root.synchronize_selection_dialog(lease(1, projection("下書き⭐️")))
        .expect("attach");
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    let (_, focus) = frame(&context, &mut root, vec![], &mut host);
    let ax = focus.platform_output.accesskit_update.as_ref().expect("AX");
    assert!(ax.nodes.iter().any(|(id, node)| *id == ax.focus
        && node.role() == egui::accesskit::Role::TextInput
        && node.label() == Some("mode1")));
    for key_code in [
        egui::Key::ArrowUp,
        egui::Key::ArrowUp,
        egui::Key::ArrowUp,
        egui::Key::ArrowDown,
        egui::Key::ArrowDown,
    ] {
        let (result, _) = frame(&context, &mut root, key(key_code), &mut host);
        assert!(result.forward_events_once(&mut host).is_err());
    }
    assert_eq!(
        host.operations,
        vec![
            SelectionDialogOperation::QueryHistoryNavigated {
                mode: target(1),
                target: Some(target(3)),
                value: "最新".into(),
                direction: SearchQueryHistoryDirection::Older
            },
            SelectionDialogOperation::QueryHistoryNavigated {
                mode: target(1),
                target: Some(target(4)),
                value: "最古".into(),
                direction: SearchQueryHistoryDirection::Older
            },
            SelectionDialogOperation::QueryHistoryNavigated {
                mode: target(1),
                target: Some(target(3)),
                value: "最新".into(),
                direction: SearchQueryHistoryDirection::Newer
            },
            SelectionDialogOperation::QueryHistoryNavigated {
                mode: target(1),
                target: None,
                value: "下書き⭐️".into(),
                direction: SearchQueryHistoryDirection::Newer
            },
        ]
    );
    let (_, output) = frame(&context, &mut root, vec![], &mut host);
    let ax = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AX");
    assert!(ax.nodes.iter().any(|(id, node)| *id == ax.focus
        && node.label() == Some("mode1")
        && node.value() == Some("下書き⭐️")));
}

#[test]
fn equal_history_labels_and_draft_advance_cursor_without_duplicate_events() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let mut p = projection("同じ⭐️");
    if let SelectionDialogProjection::Search(search) = &mut p {
        search.modes[0].history = vec![row(3, "同じ⭐️"), row(4, "同じ⭐️"), row(6, "別")];
    }
    root.synchronize_selection_dialog(lease(1, p)).unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    for code in [
        egui::Key::ArrowUp,
        egui::Key::ArrowUp,
        egui::Key::ArrowUp,
        egui::Key::ArrowDown,
        egui::Key::ArrowDown,
        egui::Key::ArrowDown,
    ] {
        frame(&context, &mut root, key(code), &mut host);
    }
    assert_eq!(
        host.operations,
        vec![
            SelectionDialogOperation::QueryHistoryNavigated {
                mode: target(1),
                target: Some(target(6)),
                value: "別".into(),
                direction: SearchQueryHistoryDirection::Older
            },
            SelectionDialogOperation::QueryHistoryNavigated {
                mode: target(1),
                target: Some(target(4)),
                value: "同じ⭐️".into(),
                direction: SearchQueryHistoryDirection::Newer
            },
        ]
    );
}

#[test]
fn normal_query_edit_resets_traversal_and_becomes_next_draft() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    root.synchronize_selection_dialog(lease(1, projection("元")))
        .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    frame(
        &context,
        &mut root,
        vec![egui::Event::Text("追記".into())],
        &mut host,
    );
    let edited = match host.operations.last() {
        Some(SelectionDialogOperation::QueryChanged { value, .. }) => value.clone(),
        other => panic!("expected ordinary query edit: {other:?}"),
    };
    let before = host.operations.len();
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    assert_eq!(host.operations.len(), before);
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    assert!(
        matches!(host.operations.last(), Some(SelectionDialogOperation::QueryHistoryNavigated { target: None, value, .. }) if value == &edited)
    );
}
