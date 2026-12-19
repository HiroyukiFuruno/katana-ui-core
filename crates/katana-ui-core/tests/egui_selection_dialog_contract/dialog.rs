use super::*;

#[test]
fn search_dialog_mode_switch_does_not_keep_stale_input_enter_focus() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let mut second = mode(2);
    second.history = vec![SearchResultRow {
        target: target(8),
        label: "切替後履歴".into(),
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
                modes: vec![mode(1), second],
                active_mode: target(1),
            }),
        )
        .expect("lease"),
    )
    .expect("attach");
    for _ in 0..3 {
        frame(&context, &mut root, Vec::new(), &mut host);
    }
    let (_, initial) = frame(&context, &mut root, Vec::new(), &mut host);
    frame(
        &context,
        &mut root,
        ax_activate(&initial, "mode2"),
        &mut host,
    );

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
                    .any(|(id, node)| *id == update.focus && node.label() == Some("切替後履歴"))
            });
        if focused_history {
            break;
        }
    }
    assert!(
        focused_history,
        "Tab must focus the switched mode history item"
    );

    let before = host.operations.len();
    frame(&context, &mut root, key(egui::Key::Enter), &mut host);
    assert_eq!(
        &host.operations[before..],
        &[SelectionDialogOperation::HistorySelected {
            mode: target(2),
            target: target(8),
        }]
    );
}

#[test]
fn selection_dialog_lease_flags_and_validation_errors_are_explicit() {
    let file_projection = SelectionDialogProjection::File(FileSelectionProjection {
        items: Vec::new(),
        failure: None,
    });
    let lease = SelectionDialogProjectionLease::new(1, "closed", controls(), file_projection)
        .expect("empty file projection")
        .open(false)
        .disabled(true)
        .readonly(true);
    assert!(matches!(
        SelectionDialogProjectionLease::new(
            2,
            "missing",
            controls(),
            SelectionDialogProjection::Search(SearchResultProjection {
                modes: vec![mode(1)],
                active_mode: target(9),
            }),
        ),
        Err(SelectionDialogProjectionError::MissingMode)
    ));
    let error = SelectionDialogProjectionError::MissingMode;
    assert_eq!(
        error.to_string(),
        "selection dialog projection rejected: MissingMode"
    );

    let context = egui::Context::default();
    let mut dialog_root = root();
    let mut host = Host::default();
    dialog_root
        .synchronize_selection_dialog(lease)
        .expect("closed lease");
    let (_frame, output) = frame(&context, &mut dialog_root, Vec::new(), &mut host);
    assert!(
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .is_none_or(|update| {
                update
                    .nodes
                    .iter()
                    .all(|(_, node)| node.label() != Some("closed"))
            })
    );
    assert!(host.operations.is_empty());
}
