use super::*;

#[test]
fn search_dialog_query_and_modes_are_owned_by_the_same_root() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let projection = SelectionDialogProjection::Search(SearchResultProjection {
        modes: vec![mode(1), mode(2)],
        active_mode: target(1),
    });
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(1, "検索結果", controls(), projection).expect("lease"),
    )
    .expect("attach");
    for _ in 0..3 {
        frame(&context, &mut root, Vec::new(), &mut host);
    }
    let (_, focused) = frame(&context, &mut root, Vec::new(), &mut host);
    let update = focused
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("query AX");
    assert!(
        update.nodes.iter().any(|(id, node)| {
            *id == update.focus
                && node.role() == egui::accesskit::Role::TextInput
                && node.label() == Some("mode1")
        }),
        "the modal must focus its query without host intervention: focus={:?}, nodes={:?}",
        update.focus,
        update
            .nodes
            .iter()
            .map(|(id, node)| (id, node.role(), node.label()))
            .collect::<Vec<_>>()
    );
    for label in ["mode1", "含める", "除外"] {
        assert!(
            update.nodes.iter().any(|(_, node)| {
                node.role() == egui::accesskit::Role::TextInput && node.label() == Some(label)
            }),
            "missing localized input label: {label}"
        );
    }
    frame(
        &context,
        &mut root,
        vec![egui::Event::Text("日本語⭐️".into())],
        &mut host,
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::QueryChanged {
                mode: target(1),
                value: "日本語⭐️".into()
            })
    );
    frame(&context, &mut root, key(egui::Key::Enter), &mut host);
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::SearchRequested { mode: target(1) })
    );
    assert!(host.text_changes.is_empty());
}

pub(super) fn ax_click(output: &egui::FullOutput, label: &str) -> Vec<egui::Event> {
    let update = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AX update");
    let (id, node) = update
        .nodes
        .iter()
        .find(|(_, node)| {
            node.role() == egui::accesskit::Role::Button && node.label() == Some(label)
        })
        .expect(label);
    assert!(!node.is_disabled(), "{label}");
    vec![egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            target_tree: egui::accesskit::TreeId::ROOT,
            action: egui::accesskit::Action::Click,
            target_node: *id,
            data: None,
        },
    )]
}

#[test]
fn search_dialog_tab_enter_activates_history_instead_of_searching() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let mut search = mode(1);
    search.history = vec![SearchResultRow {
        target: target(7),
        label: "履歴項目".into(),
        auxiliary_label: None,
        snippet: None,
        highlights: Vec::new(),
        disabled: false,
    }];
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(
            1,
            "検索",
            controls(),
            SelectionDialogProjection::Search(SearchResultProjection {
                modes: vec![search],
                active_mode: target(1),
            }),
        )
        .expect("lease"),
    )
    .expect("attach");
    for _ in 0..3 {
        frame(&context, &mut root, Vec::new(), &mut host);
    }

    let mut focused_history = false;
    for _ in 0..12 {
        let (_, output) = frame(&context, &mut root, key(egui::Key::Tab), &mut host);
        let update = output.platform_output.accesskit_update.as_ref();
        focused_history = update.is_some_and(|update| {
            update
                .nodes
                .iter()
                .any(|(id, node)| *id == update.focus && node.label() == Some("履歴項目"))
        });
        if focused_history {
            break;
        }
    }
    assert!(focused_history, "Tab must focus the history item");

    let before = host.operations.len();
    frame(&context, &mut root, key(egui::Key::Enter), &mut host);
    assert_eq!(
        &host.operations[before..],
        &[SelectionDialogOperation::HistorySelected {
            mode: target(1),
            target: target(7),
        }]
    );
}
