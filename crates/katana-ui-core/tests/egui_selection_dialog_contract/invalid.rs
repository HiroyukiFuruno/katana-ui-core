use super::*;

#[test]
fn search_dialog_full_root_routes_history_filters_and_rejects_invalid_leases() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let mut first = mode(1);
    first.include = Some(String::new());
    first.exclude = Some(String::new());
    first.history = vec![SearchResultRow {
        target: target(7),
        label: "履歴⭐️".into(),
        auxiliary_label: None,
        snippet: None,
        highlights: vec![(0, "履歴".len())],
        disabled: false,
    }];
    let projection = SelectionDialogProjection::Search(SearchResultProjection {
        modes: vec![first, mode(2)],
        active_mode: target(1),
    });
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(1, "検索", controls(), projection).expect("lease"),
    )
    .expect("attach");
    for _ in 0..3 {
        frame(&context, &mut root, Vec::new(), &mut host);
    }
    frame(&context, &mut root, Vec::new(), &mut host);
    frame(&context, &mut root, key(egui::Key::Tab), &mut host);
    frame(
        &context,
        &mut root,
        vec![egui::Event::Text("日本語".into())],
        &mut host,
    );
    let (_, output) = frame(&context, &mut root, key(egui::Key::Tab), &mut host);
    frame(
        &context,
        &mut root,
        vec![egui::Event::Text("⭐️".into())],
        &mut host,
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::IncludeChanged {
                mode: target(1),
                value: "日本語".into()
            })
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::ExcludeChanged {
                mode: target(1),
                value: "⭐️".into()
            })
    );
    frame(
        &context,
        &mut root,
        ax_click(&output, "履歴削除"),
        &mut host,
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::HistoryDeleted {
                mode: target(1),
                target: target(7)
            })
    );

    let duplicate = SearchResultProjection {
        modes: vec![mode(1), mode(1)],
        active_mode: target(1),
    };
    assert!(matches!(
        SelectionDialogProjectionLease::new(
            2,
            "重複",
            controls(),
            SelectionDialogProjection::Search(duplicate),
        ),
        Err(SelectionDialogProjectionError::DuplicateTarget)
    ));
    let invalid = SearchResultRow {
        target: target(8),
        label: "⭐️".into(),
        auxiliary_label: None,
        snippet: None,
        highlights: vec![(1, 2)],
        disabled: false,
    };
    let invalid_mode = SearchResultMode {
        results: vec![invalid],
        ..mode(1)
    };
    assert!(matches!(
        SelectionDialogProjectionLease::new(
            3,
            "不正",
            controls(),
            SelectionDialogProjection::Search(SearchResultProjection {
                modes: vec![invalid_mode],
                active_mode: target(1),
            }),
        ),
        Err(SelectionDialogProjectionError::InvalidHighlight)
    ));
    assert!(matches!(
        root.synchronize_selection_dialog(
            SelectionDialogProjectionLease::new(
                0,
                "stale",
                controls(),
                SelectionDialogProjection::Search(SearchResultProjection {
                    modes: vec![mode(1)],
                    active_mode: target(1),
                }),
            )
            .expect("stale lease")
        ),
        Err(SelectionDialogProjectionError::StaleRevision { .. })
    ));
}

pub(super) fn invalid_filter_line(output: &egui::FullOutput, color: egui::Color32) -> egui::Rect {
    let lines: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if rect.fill == color => Some(rect.rect),
            _ => None,
        })
        .collect();
    assert_eq!(lines.len(), 1, "only the invalid filter should be marked");
    assert_eq!(lines[0].height(), 2.0);
    assert!(lines[0].width() > 0.0);
    lines[0]
}
