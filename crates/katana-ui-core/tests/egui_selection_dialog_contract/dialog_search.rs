use super::*;

#[test]
fn search_dialog_snippet_history_row_is_displayed_and_selectable() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let mut search = mode(1);
    search.history = vec![SearchResultRow {
        target: target(7),
        label: "履歴snippet".into(),
        auxiliary_label: None,
        snippet: Some("本文内の一致箇所".into()),
        highlights: vec![(0, "本文".len())],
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
        focused_history = output
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| {
                update
                    .nodes
                    .iter()
                    .any(|(id, node)| *id == update.focus && node.label() == Some("履歴snippet"))
            });
        if focused_history {
            break;
        }
    }
    assert!(focused_history, "Tab must focus the snippet history item");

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

#[test]
fn selection_dialog_narrow_search_scrolls_results_and_selects_last_result() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let mut search_mode = mode(1);
    search_mode.searched = true;
    search_mode.results = (0..40)
        .map(|value| SearchResultRow {
            target: target(value),
            label: format!("検索結果 {value}"),
            auxiliary_label: None,
            snippet: None,
            highlights: vec![],
            disabled: false,
        })
        .collect();
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(
            1,
            "狭幅検索",
            controls(),
            SelectionDialogProjection::Search(SearchResultProjection {
                modes: vec![search_mode],
                active_mode: target(1),
            }),
        )
        .expect("lease"),
    )
    .expect("attach");
    let (_, initial) = frame_width(&context, &mut root, Vec::new(), &mut host, 320.0);
    let initial_update = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("initial search AccessKit update");
    let initial_last = initial_update
        .nodes
        .iter()
        .find_map(|(_, node)| (node.label() == Some("検索結果 39")).then_some(node))
        .expect("initial last search result");
    let initial_bounds = initial_last.bounds().expect("initial last bounds");
    assert!(initial_bounds.y0 > 640.0 || initial_bounds.y1 < 0.0);
    for _ in 0..40 {
        frame_width(
            &context,
            &mut root,
            key(egui::Key::ArrowDown),
            &mut host,
            320.0,
        );
    }
    let (_, idle) = frame_width(&context, &mut root, Vec::new(), &mut host, 320.0);
    let update = idle
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("idle search AccessKit update");
    let last = update
        .nodes
        .iter()
        .find_map(|(_, node)| (node.label() == Some("検索結果 39")).then_some(node))
        .expect("last search result after scroll");
    let bounds = last.bounds().expect("last search result bounds");
    assert!(bounds.x0 >= 0.0 && bounds.x1 <= 320.0);
    assert!(bounds.y0 >= 0.0 && bounds.y1 <= 640.0);
    frame_width(
        &context,
        &mut root,
        ax_click(&idle, "検索結果 39"),
        &mut host,
        320.0,
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::ResultSelected {
                mode: target(1),
                target: target(39),
            })
    );
}
