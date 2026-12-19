use super::*;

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

#[test]
fn non_query_focus_and_clear_history_reset_traversal() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    root.synchronize_selection_dialog(lease(1, projection("下書き⭐️")))
        .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    let (_, output) = frame(&context, &mut root, vec![], &mut host);
    frame(
        &context,
        &mut root,
        ax_focus_text_input(&output, "含める"),
        &mut host,
    );
    let before = host.operations.len();
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    assert!(
        host.operations[before..]
            .iter()
            .all(|op| !matches!(op, SelectionDialogOperation::QueryHistoryNavigated { .. }))
    );
    let (_, output) = frame(&context, &mut root, vec![], &mut host);
    frame(
        &context,
        &mut root,
        ax_click(&output, "履歴消去"),
        &mut host,
    );
    let (_, output) = frame(&context, &mut root, vec![], &mut host);
    frame(
        &context,
        &mut root,
        ax_focus_text_input(&output, "mode1"),
        &mut host,
    );
    let before = host.operations.len();
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    assert_eq!(host.operations.len(), before);
}

#[test]
fn deleting_history_and_switching_modes_discard_saved_draft() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    root.synchronize_selection_dialog(lease(1, projection("元")))
        .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    let (_, output) = frame(&context, &mut root, vec![], &mut host);
    frame(
        &context,
        &mut root,
        ax_click(&output, "履歴削除"),
        &mut host,
    );
    let (_, output) = frame(&context, &mut root, vec![], &mut host);
    frame(
        &context,
        &mut root,
        ax_focus_text_input(&output, "mode1"),
        &mut host,
    );
    let before = host.operations.len();
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    assert_eq!(host.operations.len(), before);
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    let (_, output) = frame(&context, &mut root, vec![], &mut host);
    frame(&context, &mut root, ax_click(&output, "mode2"), &mut host);
    let (_, output) = frame(&context, &mut root, vec![], &mut host);
    frame(&context, &mut root, ax_click(&output, "mode1"), &mut host);
    for _ in 0..2 {
        frame(&context, &mut root, vec![], &mut host);
    }
    let before = host.operations.len();
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    assert_eq!(host.operations.len(), before);
}

#[test]
fn changing_policy_discards_saved_draft() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    root.synchronize_selection_dialog(lease(1, projection("元")))
        .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(2, "検索", controls(), projection("最新")).unwrap(),
    )
    .unwrap();
    root.synchronize_selection_dialog(lease(3, projection("最新")))
        .unwrap();
    let before = host.operations.len();
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    assert_eq!(host.operations.len(), before);
}
