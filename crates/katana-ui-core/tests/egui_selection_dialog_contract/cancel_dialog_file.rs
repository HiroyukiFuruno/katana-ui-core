use super::*;

#[test]
fn file_dialog_tab_enter_on_cancel_does_not_replay_selected_row() {
    for (value, navigable, selectable) in [(1, true, false), (2, false, true)] {
        let context = egui::Context::default();
        let mut root = root();
        let mut host = Host::default();
        root.synchronize_selection_dialog(
            SelectionDialogProjectionLease::new(
                1,
                "ファイル選択",
                controls(),
                SelectionDialogProjection::File(FileSelectionProjection {
                    items: vec![FileSelectionItem {
                        target: target(value),
                        label: format!("項目{value}"),
                        depth: 0,
                        navigable,
                        selectable,
                        disabled: false,
                    }],
                    failure: None,
                }),
            )
            .expect("lease"),
        )
        .expect("attach");
        for _ in 0..3 {
            frame(&context, &mut root, Vec::new(), &mut host);
        }
        frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
        let mut cancel_focused = false;
        for _ in 0..4 {
            let (_, output) = frame(&context, &mut root, key(egui::Key::Tab), &mut host);
            let cancel_id = output
                .platform_output
                .accesskit_update
                .as_ref()
                .and_then(|update| {
                    update
                        .nodes
                        .iter()
                        .find_map(|(id, node)| (node.label() == Some("取消")).then_some(*id))
                });
            cancel_focused = cancel_id.is_some_and(|id| {
                context.memory(|memory| memory.focused().map(|focused| focused.value()))
                    == Some(u64::from(id))
            });
            if cancel_focused {
                break;
            }
        }
        assert!(
            cancel_focused,
            "Tab must focus Cancel after the selected row"
        );
        let before = host.operations.len();
        frame(&context, &mut root, key(egui::Key::Enter), &mut host);
        assert_eq!(
            &host.operations[before..],
            &[SelectionDialogOperation::Cancelled]
        );
    }
}

#[test]
fn file_dialog_cancel_disabled_failure_and_stale_are_distinct() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let files = || {
        SelectionDialogProjection::File(FileSelectionProjection {
            items: vec![FileSelectionItem {
                target: target(1),
                label: "disabled".into(),
                depth: 0,
                navigable: false,
                selectable: true,
                disabled: true,
            }],
            failure: Some("Unavailable".into()),
        })
    };
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(3, "選択", controls(), files()).expect("lease"),
    )
    .expect("attach");
    frame(&context, &mut root, Vec::new(), &mut host);
    frame(&context, &mut root, key(egui::Key::Enter), &mut host);
    frame(&context, &mut root, key(egui::Key::Escape), &mut host);
    assert_eq!(
        host.operations,
        vec![
            SelectionDialogOperation::Failed {
                message: "Unavailable".into()
            },
            SelectionDialogOperation::Cancelled
        ]
    );
    assert!(matches!(
        root.synchronize_selection_dialog(
            SelectionDialogProjectionLease::new(2, "選択", controls(), files()).expect("lease")
        ),
        Err(SelectionDialogProjectionError::StaleRevision {
            current: 3,
            received: 2
        })
    ));
}

#[test]
fn search_dialog_readonly_and_disabled_leases_fail_closed_but_allow_cancel() {
    let context = egui::Context::default();
    let projection = SelectionDialogProjection::Search(SearchResultProjection {
        modes: vec![mode(1)],
        active_mode: target(1),
    });
    let mut root = root();
    let mut host = Host::default();
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(1, "readonly", controls(), projection.clone())
            .expect("lease")
            .readonly(true),
    )
    .expect("readonly attach");
    for _ in 0..3 {
        frame(&context, &mut root, Vec::new(), &mut host);
    }
    frame(
        &context,
        &mut root,
        vec![egui::Event::Text("変更".into())],
        &mut host,
    );
    frame(&context, &mut root, key(egui::Key::Enter), &mut host);
    assert!(host.operations.is_empty());
    let (_, output) = frame(&context, &mut root, Vec::new(), &mut host);
    frame(&context, &mut root, ax_click(&output, "取消"), &mut host);
    assert_eq!(host.operations, vec![SelectionDialogOperation::Closed]);

    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(2, "disabled", controls(), projection)
            .expect("lease")
            .disabled(true),
    )
    .expect("disabled attach");
    let before = host.operations.len();
    frame(
        &context,
        &mut root,
        vec![egui::Event::Text("変更".into())],
        &mut host,
    );
    frame(&context, &mut root, key(egui::Key::Enter), &mut host);
    assert_eq!(before, host.operations.len());
}
