use super::*;

#[test]
fn location_sort_orders_by_file_line_and_column() {
    let options = DiagnosticsListOptions {
        sort_by: DiagnosticsSortBy::Location,
        ..DiagnosticsListOptions::default()
    };
    let ordered = vec![
        DiagnosticItem::new(
            "later-file",
            DiagnosticSeverity::Warning,
            "later file",
            DiagnosticLocation::new("src/z.rs", 1, 1),
        ),
        DiagnosticItem::new(
            "later-column",
            DiagnosticSeverity::Warning,
            "later column",
            DiagnosticLocation::new("src/a.rs", 2, 8),
        ),
        DiagnosticItem::new(
            "earlier-column",
            DiagnosticSeverity::Warning,
            "earlier column",
            DiagnosticLocation::new("src/a.rs", 2, 3),
        ),
    ];

    let snapshot = DiagnosticsListPlanner::snapshot(&ordered, &options);

    assert_eq!(
        vec![id("earlier-column"), id("later-column"), id("later-file")],
        snapshot.visible_ids
    );
}

#[test]
fn bulk_preview_renders_then_closes_after_typed_confirmation() {
    let mut list = DiagnosticsList::new("Diagnostics")
        .item(item_with_fix("error-a"))
        .bulk_preview(ModalOverlay::new("Bulk fix preview").child(Text::new("Apply safe fixes")));
    let events = list.apply_action(DiagnosticsListAction::OpenBulkPreview);
    let tree = UiTree::new(list.clone());

    assert!(matches!(
        events.as_slice(),
        [DiagnosticsListEvent::BulkFixPreviewOpened]
    ));
    assert!(
        tree.root()
            .children()
            .iter()
            .any(|it| it.kind() == UiNodeKind::ModalOverlay)
    );

    let events = list.apply_action(DiagnosticsListAction::ConfirmBulkApply);
    let tree = UiTree::new(list.clone());

    assert!(matches!(
        events.as_slice(),
        [DiagnosticsListEvent::BulkFixApplied { .. }]
    ));
    assert!(!list.render_snapshot().state.bulk_preview_open);
    assert!(
        tree.root()
            .children()
            .iter()
            .all(|it| it.kind() != UiNodeKind::ModalOverlay)
    );
}

#[test]
fn severity_filter_renders_chip_row_with_selected_state() {
    let options = DiagnosticsListOptions {
        severity_filter: [DiagnosticSeverity::Error, DiagnosticSeverity::Warning]
            .into_iter()
            .collect(),
        ..DiagnosticsListOptions::default()
    };
    let tree = UiTree::new(
        DiagnosticsList::new("Diagnostics")
            .option(options)
            .item(item_with_fix("error-a")),
    );
    let chips = tree
        .root()
        .children()
        .iter()
        .filter(|it| it.kind() == UiNodeKind::Chip)
        .collect::<Vec<_>>();

    assert_eq!(4, chips.len());
    assert!(
        chips
            .iter()
            .any(|it| { it.props().label == "Error" && it.props().interaction.has_selection })
    );
    assert!(
        chips
            .iter()
            .any(|it| { it.props().label == "Info" && !it.props().interaction.has_selection })
    );
}

#[test]
fn keyboard_enter_requests_navigation_and_arrow_right_toggles_preview() {
    let mut list = DiagnosticsList::new("Diagnostics").item(item_with_fix("error-a"));
    list.apply_action(DiagnosticsListAction::Keyboard(
        DiagnosticKeyboardInput::ArrowDown,
    ));
    let navigate = list.apply_action(DiagnosticsListAction::Keyboard(
        DiagnosticKeyboardInput::Enter,
    ));
    let expand = list.apply_action(DiagnosticsListAction::Keyboard(
        DiagnosticKeyboardInput::ArrowRight,
    ));
    let collapse = list.apply_action(DiagnosticsListAction::Keyboard(
        DiagnosticKeyboardInput::ArrowLeft,
    ));

    assert!(matches!(
        navigate.as_slice(),
        [DiagnosticsListEvent::NavigateRequested { id }] if id.as_str() == "error-a"
    ));
    assert!(matches!(
        expand.as_slice(),
        [DiagnosticsListEvent::DiagnosticFixPreviewToggled { id, expanded }]
            if id.as_str() == "error-a" && *expanded
    ));
    assert!(matches!(
        collapse.as_slice(),
        [DiagnosticsListEvent::DiagnosticFixPreviewToggled { id, expanded }]
            if id.as_str() == "error-a" && !*expanded
    ));
}
