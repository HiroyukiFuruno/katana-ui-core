use super::*;

#[test]
fn root_input_drives_projection_without_relaxing_strict_validator() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let mode = |row: SearchResultRow| SearchResultMode {
        target: target(1),
        label: "query".into(),
        query: String::new(),
        include: None,
        exclude: None,
        options: vec![],
        history: vec![],
        results: vec![row],
        searched: true,
    };
    let row = |highlights| SearchResultRow {
        target: target(2),
        label: "結果".into(),
        auxiliary_label: None,
        snippet: Some("⭐️".into()),
        highlights,
        disabled: false,
    };
    let projection = |row| {
        SelectionDialogProjection::Search(SearchResultProjection {
            modes: vec![mode(row)],
            active_mode: target(1),
        })
    };
    assert!(matches!(
        SelectionDialogProjectionLease::new(1, "検索", controls(), projection(row(vec![(3, 6)]))),
        Err(SelectionDialogProjectionError::InvalidHighlight)
    ));
    let mut initial = mode(row(vec![]));
    initial.results.clear();
    initial.searched = false;
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(
            1,
            "検索",
            controls(),
            SelectionDialogProjection::Search(SearchResultProjection {
                modes: vec![initial],
                active_mode: target(1),
            }),
        )
        .unwrap(),
    )
    .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    frame(
        &context,
        &mut root,
        vec![egui::Event::Text("検索".into())],
        &mut host,
    );
    assert!(host.operations.iter().any(
        |op| matches!(op, SelectionDialogOperation::QueryChanged { value, .. } if value == "検索")
    ));
    let logical = [(3, 6)];
    let projected = SearchHighlightProjection::new("⭐️", &logical).unwrap();
    let mut result_mode = mode(row(projected.display_ranges().to_vec()));
    result_mode.query = "検索".into();
    result_mode.results.push(SearchResultRow {
        target: target(3),
        label: "隣接結果".into(),
        auxiliary_label: None,
        snippet: Some("隣⭐️".into()),
        highlights: vec![],
        disabled: false,
    });
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(
            2,
            "検索",
            controls(),
            SelectionDialogProjection::Search(SearchResultProjection {
                modes: vec![result_mode],
                active_mode: target(1),
            }),
        )
        .unwrap(),
    )
    .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    let (_, output) = frame(&context, &mut root, vec![], &mut host);
    let ax = output.platform_output.accesskit_update.unwrap();
    let snippet = |label| {
        let (id, node) = ax
            .nodes
            .iter()
            .find(|(_, node)| node.label() == Some(label))
            .unwrap();
        (*id, node.bounds().unwrap())
    };
    let (first_id, first) = snippet("⭐️");
    let (second_id, second) = snippet("隣⭐️");
    for (id, other, bounds) in [(first_id, second_id, first), (second_id, first_id, second)] {
        frame(
            &context,
            &mut root,
            vec![egui::Event::PointerMoved(egui::pos2(
                bounds.x0 as f32 + 12.0,
                bounds.y0 as f32 + 10.0,
            ))],
            &mut host,
        );
        let hits = context.interaction_snapshot(|snapshot| {
            snapshot
                .contains_pointer
                .iter()
                .copied()
                .collect::<Vec<_>>()
        });
        assert!(
            hits.iter().any(|target| target.accesskit_id() == id),
            "expected {id:?} at {bounds:?}, pointer {:?}, hits {:?}",
            context.pointer_hover_pos(),
            hits.iter()
                .map(|target| (
                    target.accesskit_id(),
                    context.read_response(*target).map(|r| r.rect)
                ))
                .collect::<Vec<_>>()
        );
        assert!(!hits.iter().any(|target| target.accesskit_id() == other));
    }
    assert_eq!(projected.logical_ranges(), &logical);
}
