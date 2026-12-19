use super::*;

pub(super) fn controls() -> KucDialogControls {
    KucDialogControls {
        cancel: "取消".into(),
        select: "選択".into(),
        search: "検索".into(),
        include: "含める".into(),
        exclude: "除外".into(),
        clear_history: "履歴消去".into(),
        delete_history: "履歴削除".into(),
        empty: "結果なし".into(),
    }
}

pub(super) fn mode(value: u8) -> SearchResultMode {
    SearchResultMode {
        target: target(value),
        label: format!("mode{value}"),
        query: String::new(),
        include: Some(String::new()),
        exclude: Some(String::new()),
        options: Vec::new(),
        history: Vec::new(),
        results: Vec::new(),
        searched: false,
    }
}

pub(super) fn row(id: u8, label: &str) -> SearchResultRow {
    SearchResultRow {
        target: target(id),
        label: label.into(),
        auxiliary_label: None,
        snippet: None,
        highlights: vec![],
        disabled: false,
    }
}

pub(super) fn projection(query: &str) -> SelectionDialogProjection {
    let mut first = mode(1);
    first.query = query.into();
    first.history = vec![row(3, "最新"), row(4, "最古")];
    first.results = vec![row(5, "結果")];
    SelectionDialogProjection::Search(SearchResultProjection {
        modes: vec![first, mode(2)],
        active_mode: target(1),
    })
}

pub(super) fn lease(
    revision: u64,
    projection: SelectionDialogProjection,
) -> SelectionDialogProjectionLease {
    SelectionDialogProjectionLease::new(revision, "検索", controls(), projection)
        .expect("lease")
        .query_arrow_key_policy(target(1), SearchQueryArrowKeyPolicy::History)
        .expect("policy")
}

#[test]
fn same_projection_preserves_cursor_and_stale_lease_cannot_reset_it() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    root.synchronize_selection_dialog(lease(1, projection("下書き⭐️")))
        .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    root.synchronize_selection_dialog(lease(2, projection("最新")))
        .unwrap();
    assert!(
        root.synchronize_selection_dialog(lease(2, projection("wrong")))
            .is_err()
    );
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    assert!(
        matches!(host.operations.last(), Some(SelectionDialogOperation::QueryHistoryNavigated { target: None, value, .. }) if value == "下書き⭐️")
    );
}

#[test]
fn ime_arrows_are_not_history_navigation() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    root.synchronize_selection_dialog(lease(1, projection("")))
        .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    let mut events = vec![egui::Event::Ime(egui::ImeEvent::Preedit {
        text: "にほん".into(),
        active_range_chars: None,
    })];
    events.extend(key(egui::Key::ArrowUp));
    frame(&context, &mut root, events, &mut host);
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    let mut events = vec![egui::Event::Ime(egui::ImeEvent::Commit("日本".into()))];
    events.extend(key(egui::Key::ArrowUp));
    frame(&context, &mut root, events, &mut host);
    assert!(host.operations.iter().all(|op| !matches!(
        op,
        SelectionDialogOperation::QueryHistoryNavigated { .. }
            | SelectionDialogOperation::ResultSelected { .. }
            | SelectionDialogOperation::SearchRequested { .. }
    )));
}

#[test]
fn invalid_mode_policy_is_rejected_and_default_navigates_results() {
    assert!(
        SelectionDialogProjectionLease::new(1, "検索", controls(), projection(""))
            .unwrap()
            .query_arrow_key_policy(target(99), SearchQueryArrowKeyPolicy::History)
            .is_err()
    );
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(1, "検索", controls(), projection("")).unwrap(),
    )
    .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    frame(&context, &mut root, key(egui::Key::Enter), &mut host);
    assert_eq!(
        host.operations.last(),
        Some(&SelectionDialogOperation::ResultSelected {
            mode: target(1),
            target: target(5)
        })
    );
}

#[test]
fn file_lease_rejects_search_policy() {
    let file = SelectionDialogProjection::File(FileSelectionProjection {
        items: vec![],
        failure: None,
    });
    assert!(
        SelectionDialogProjectionLease::new(1, "選択", controls(), file)
            .unwrap()
            .query_arrow_key_policy(target(1), SearchQueryArrowKeyPolicy::History)
            .is_err()
    );
}
