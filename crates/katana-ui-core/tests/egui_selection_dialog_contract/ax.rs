use super::*;

pub(super) fn ax_focus_text_input(output: &egui::FullOutput, label: &str) -> Vec<egui::Event> {
    let update = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AX update");
    let (id, node) = update
        .nodes
        .iter()
        .find(|(_, node)| {
            node.role() == egui::accesskit::Role::TextInput && node.label() == Some(label)
        })
        .expect(label);
    assert!(!node.is_disabled(), "{label}");
    vec![egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            target_tree: egui::accesskit::TreeId::ROOT,
            action: egui::accesskit::Action::Focus,
            target_node: *id,
            data: None,
        },
    )]
}

pub(super) fn ax_activate(output: &egui::FullOutput, label: &str) -> Vec<egui::Event> {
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
fn search_dialog_history_query_invalidates_keyboard_result_before_enter() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let mut search = mode(1);
    search.searched = true;
    search.history = vec![SearchResultRow {
        target: target(7),
        label: "履歴query".into(),
        auxiliary_label: None,
        snippet: None,
        highlights: Vec::new(),
        disabled: false,
    }];
    search.results = vec![SearchResultRow {
        target: target(6),
        label: "旧結果".into(),
        auxiliary_label: None,
        snippet: None,
        highlights: Vec::new(),
        disabled: false,
    }];
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(
            1,
            "履歴選択",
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

    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    let (_, before_history) = frame(&context, &mut root, Vec::new(), &mut host);
    frame(
        &context,
        &mut root,
        ax_click(&before_history, "履歴query"),
        &mut host,
    );
    assert_eq!(
        host.operations.last(),
        Some(&SelectionDialogOperation::HistorySelected {
            mode: target(1),
            target: target(7),
        })
    );

    let (_, history_query) = frame(&context, &mut root, Vec::new(), &mut host);
    let update = history_query
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("history query AX");
    let query = update
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| {
            node.role() == egui::accesskit::Role::TextInput && node.label() == Some("mode1")
        })
        .expect("query input");
    assert_eq!(query.value(), Some("履歴query"));
    frame(
        &context,
        &mut root,
        ax_focus_text_input(&history_query, "mode1"),
        &mut host,
    );

    let before_enter = host.operations.len();
    frame(&context, &mut root, key(egui::Key::Enter), &mut host);
    assert_eq!(
        &host.operations[before_enter..],
        &[SelectionDialogOperation::SearchRequested { mode: target(1) }]
    );
    assert!(!host.operations.iter().any(|operation| {
        matches!(
            operation,
            SelectionDialogOperation::ResultSelected {
                target: selected_target,
                ..
            } if *selected_target == target(6)
        )
    }));
}
