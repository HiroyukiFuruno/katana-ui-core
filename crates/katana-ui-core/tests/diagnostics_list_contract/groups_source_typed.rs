use super::*;

#[test]
fn groups_filters_and_sorts_deterministically() {
    let options = DiagnosticsListOptions {
        group_by: DiagnosticsGroupBy::Severity,
        sort_by: DiagnosticsSortBy::Severity,
        severity_filter: [DiagnosticSeverity::Error, DiagnosticSeverity::Hint]
            .into_iter()
            .collect(),
        ..DiagnosticsListOptions::default()
    };
    let snapshot = DiagnosticsListPlanner::snapshot(&items(), &options);

    assert_eq!(2, snapshot.total_count);
    assert_eq!("Error", snapshot.groups[0].key);
    assert_eq!("Hint", snapshot.groups[1].key);
    assert_eq!(1, snapshot.groups[0].count);
    assert_eq!(1, snapshot.groups[1].count);
}

#[test]
fn group_by_source_and_location_preserves_typed_groups() {
    let source_options = DiagnosticsListOptions {
        group_by: DiagnosticsGroupBy::Source,
        ..DiagnosticsListOptions::default()
    };
    let location_options = DiagnosticsListOptions {
        group_by: DiagnosticsGroupBy::Location,
        ..DiagnosticsListOptions::default()
    };

    let source_snapshot = DiagnosticsListPlanner::snapshot(&items(), &source_options);
    let location_snapshot = DiagnosticsListPlanner::snapshot(&items(), &location_options);

    assert_eq!("rustc", source_snapshot.groups[0].key);
    assert_eq!("clippy", source_snapshot.groups[1].key);
    assert_eq!("src/lib.rs", location_snapshot.groups[0].key);
    assert_eq!("src/main.rs", location_snapshot.groups[1].key);
}

#[test]
fn source_sort_orders_by_typed_source_and_state_identity_is_public() {
    let options = DiagnosticsListOptions {
        sort_by: DiagnosticsSortBy::Source,
        ..DiagnosticsListOptions::default()
    };
    let list = DiagnosticsList::new("Diagnostics")
        .option(options.clone())
        .item(item_with_fix("error-a"))
        .item(item_without_fix("warning-a"));

    assert!(!list.state_id().as_str().is_empty());
    assert_eq!(
        vec![id("warning-a"), id("error-a")],
        DiagnosticsListPlanner::snapshot(&items()[0..2], &options).visible_ids
    );
}

#[test]
fn expanded_fix_preview_renders_code_diff_with_distinct_state() {
    let mut list = DiagnosticsList::new("Diagnostics").item(item_with_fix("error-a"));
    list.apply_action(DiagnosticsListAction::ToggleFixPreview(id("error-a")));
    let tree = UiTree::new(list);
    let root = tree.root();

    assert_eq!(UiNodeKind::DiagnosticsList, root.kind());
    let preview = root
        .children()
        .iter()
        .find(|it| it.kind() == UiNodeKind::CodeDiff);
    assert!(preview.is_some());
    assert!(preview.is_some_and(|it| root.props().state_id != it.props().state_id));
}

#[test]
fn keyboard_arrows_and_shift_f8_move_selection_through_visible_items() {
    let options = DiagnosticsListOptions {
        severity_filter: [DiagnosticSeverity::Error, DiagnosticSeverity::Warning]
            .into_iter()
            .collect(),
        ..DiagnosticsListOptions::default()
    };
    let mut list = DiagnosticsList::new("Diagnostics")
        .option(options)
        .item(item_with_fix("error-a"))
        .item(item_without_fix("warning-a"))
        .item(item_with_fix("error-b"));

    let first = list.apply_action(DiagnosticsListAction::Keyboard(
        DiagnosticKeyboardInput::ArrowDown,
    ));
    let second = list.apply_action(DiagnosticsListAction::Keyboard(
        DiagnosticKeyboardInput::ArrowDown,
    ));
    let previous = list.apply_action(DiagnosticsListAction::Keyboard(
        DiagnosticKeyboardInput::ArrowUp,
    ));
    let next_error =
        list.apply_action(DiagnosticsListAction::Keyboard(DiagnosticKeyboardInput::F8));
    let previous_error = list.apply_action(DiagnosticsListAction::Keyboard(
        DiagnosticKeyboardInput::ShiftF8,
    ));

    assert!(matches!(
        first.as_slice(),
        [DiagnosticsListEvent::DiagnosticSelected { id }] if id.as_str() == "error-a"
    ));
    assert!(matches!(
        second.as_slice(),
        [DiagnosticsListEvent::DiagnosticSelected { id }] if id.as_str() == "warning-a"
    ));
    assert!(matches!(
        previous.as_slice(),
        [DiagnosticsListEvent::DiagnosticSelected { id }] if id.as_str() == "error-a"
    ));
    assert!(matches!(
        next_error.as_slice(),
        [DiagnosticsListEvent::DiagnosticSelected { id }] if id.as_str() == "error-b"
    ));
    assert!(matches!(
        previous_error.as_slice(),
        [DiagnosticsListEvent::DiagnosticSelected { id }] if id.as_str() == "error-a"
    ));
}

pub(super) fn items() -> Vec<DiagnosticItem> {
    vec![
        item_with_fix("error-a"),
        item_without_fix("warning-a"),
        DiagnosticItem::new(
            "hint-a",
            DiagnosticSeverity::Hint,
            "Unused import",
            DiagnosticLocation::new("src/lib.rs", 1, 1),
        ),
    ]
}

pub(super) fn item_with_fix(id: &str) -> DiagnosticItem {
    DiagnosticItem::new(
        id,
        DiagnosticSeverity::Error,
        "Syntax error",
        DiagnosticLocation::new("src/lib.rs", 3, 12),
    )
    .source("rustc")
    .quickfix(DiagnosticAction::new("fix", "Apply fix"))
    .fix_preview(DiagnosticFixPreview::new(
        CodeDiff::new("Fix preview").line(CodeDiffLine {
            old_number: Some(3),
            new_number: Some(3),
            kind: CodeDiffLineKind::Added,
            text: "let value = 1;".to_string(),
        }),
    ))
}
