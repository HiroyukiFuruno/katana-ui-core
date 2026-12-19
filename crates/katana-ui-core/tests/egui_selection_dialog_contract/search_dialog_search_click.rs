use super::*;

#[test]
fn search_dialog_search_click_enter_result_and_empty_state_are_distinct() {
    let context = egui::Context::default();
    let mut dialog_root = root();
    let mut host = Host::default();
    let mut search_mode = mode(1);
    search_mode.searched = true;
    search_mode.results = vec![SearchResultRow {
        target: target(4),
        label: "結果".into(),
        auxiliary_label: None,
        snippet: None,
        highlights: Vec::new(),
        disabled: false,
    }];
    dialog_root
        .synchronize_selection_dialog(
            SelectionDialogProjectionLease::new(
                1,
                "検索",
                controls(),
                SelectionDialogProjection::Search(SearchResultProjection {
                    modes: vec![search_mode],
                    active_mode: target(1),
                }),
            )
            .expect("search lease"),
        )
        .expect("search attach");
    for _ in 0..3 {
        frame(&context, &mut dialog_root, Vec::new(), &mut host);
    }
    let (_, initial) = frame(&context, &mut dialog_root, Vec::new(), &mut host);
    let (_, searched) = frame(
        &context,
        &mut dialog_root,
        ax_activate(&initial, "検索"),
        &mut host,
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::SearchRequested { mode: target(1) })
    );
    frame(
        &context,
        &mut dialog_root,
        key(egui::Key::ArrowDown),
        &mut host,
    );
    frame(&context, &mut dialog_root, key(egui::Key::Enter), &mut host);
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::ResultSelected {
                mode: target(1),
                target: target(4)
            })
    );
    assert!(
        searched
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some("結果")))
    );

    let mut empty_root = root();
    let mut empty_host = Host::default();
    let mut empty_mode = mode(1);
    empty_mode.searched = true;
    empty_root
        .synchronize_selection_dialog(
            SelectionDialogProjectionLease::new(
                1,
                "空結果",
                controls(),
                SelectionDialogProjection::Search(SearchResultProjection {
                    modes: vec![empty_mode],
                    active_mode: target(1),
                }),
            )
            .expect("empty lease"),
        )
        .expect("empty attach");
    let (_, empty) = frame(&context, &mut empty_root, Vec::new(), &mut empty_host);
    assert!(
        empty
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some("結果なし")))
    );
}
