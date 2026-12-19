use super::*;

#[test]
fn search_dialog_routes_opaque_options_history_results_and_reopens() {
    use katana_ui_core::egui::text_command_surface::{SearchResultOption, SearchResultRow};
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let row = |value, label: &str| SearchResultRow {
        target: target(value),
        label: label.into(),
        auxiliary_label: Some("資料.txt:2".into()),
        snippet: Some("日本語⭐️".into()),
        highlights: vec![(0, 9)],
        disabled: false,
    };
    let mut first = mode(1);
    first.options = vec![SearchResultOption {
        target: target(3),
        label: "大文字区別".into(),
        enabled: true,
        selected: false,
    }];
    first.history = vec![row(4, "以前の検索"), row(5, "残す履歴")];
    first.results = vec![row(6, "検索結果")];
    first.searched = true;
    let projection = SelectionDialogProjection::Search(SearchResultProjection {
        modes: vec![first, mode(2)],
        active_mode: target(1),
    });
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(1, "検索結果画面", controls(), projection.clone())
            .expect("lease"),
    )
    .expect("attach");
    for _ in 0..2 {
        frame(&context, &mut root, vec![], &mut host);
    }
    let (_, initial) = frame(&context, &mut root, vec![], &mut host);
    let (_, output) = frame(
        &context,
        &mut root,
        ax_click(&initial, "大文字区別"),
        &mut host,
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::OptionChanged {
                mode: target(1),
                option: target(3),
                selected: true
            })
    );
    let (_, output) = frame(
        &context,
        &mut root,
        ax_click(&output, "以前の検索"),
        &mut host,
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::HistorySelected {
                mode: target(1),
                target: target(4)
            })
    );
    let (_, output) = frame(
        &context,
        &mut root,
        ax_click(&output, "履歴消去"),
        &mut host,
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::HistoryCleared { mode: target(1) })
    );
    let (_, output) = frame(
        &context,
        &mut root,
        ax_click(&output, "検索結果"),
        &mut host,
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::ResultSelected {
                mode: target(1),
                target: target(6)
            })
    );
    let (_, output) = frame(&context, &mut root, ax_click(&output, "mode2"), &mut host);
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::ModeChanged { mode: target(2) })
    );
    frame(&context, &mut root, ax_click(&output, "取消"), &mut host);
    assert_eq!(
        host.operations.last(),
        Some(&SelectionDialogOperation::Closed)
    );
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(2, "再表示", controls(), projection).expect("lease"),
    )
    .expect("reopen");
    let (_, output) = frame(&context, &mut root, vec![], &mut host);
    assert!(
        output
            .platform_output
            .accesskit_update
            .expect("AX")
            .nodes
            .iter()
            .any(|(_, node)| node.label() == Some("再表示"))
    );
    assert!(host.text_changes.is_empty());
}
