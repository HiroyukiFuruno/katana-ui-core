use super::*;

#[test]
fn stable_sort_keeps_input_order_inside_equal_sort_keys() {
    let options = DiagnosticsListOptions {
        sort_by: DiagnosticsSortBy::Severity,
        ..DiagnosticsListOptions::default()
    };
    let ordered = vec![item_without_fix("warning-b"), item_without_fix("warning-a")];
    let snapshot = DiagnosticsListPlanner::snapshot(&ordered, &options);

    assert_eq!(vec![id("warning-b"), id("warning-a")], snapshot.visible_ids);
}

#[test]
fn rendered_selection_reports_visible_index_and_missing_selection_fallback() {
    let mut selected = DiagnosticsList::new("Diagnostics")
        .item(item_with_fix("error-a"))
        .item(item_without_fix("warning-a"));
    selected.apply_action(DiagnosticsListAction::Keyboard(
        DiagnosticKeyboardInput::ArrowDown,
    ));
    selected.apply_action(DiagnosticsListAction::Keyboard(
        DiagnosticKeyboardInput::ArrowDown,
    ));
    let selected_tree = UiTree::new(selected);

    let mut missing = DiagnosticsList::new("Diagnostics")
        .item(item_with_fix("error-a"))
        .item(item_without_fix("warning-a"));
    assert!(
        missing
            .apply_action(DiagnosticsListAction::Select(id("missing")))
            .is_empty()
    );
    assert!(missing.render_snapshot().state.selected_id.is_none());
    missing.apply_action(DiagnosticsListAction::Select(id("warning-a")));
    missing.apply_action(DiagnosticsListAction::SetSeverityFilter(
        [DiagnosticSeverity::Error].into_iter().collect(),
    ));
    let missing_tree = UiTree::new(missing);

    assert!(selected_tree.root().props().interaction.has_selection);
    assert_eq!(1, selected_tree.root().props().interaction.selected_index);
    assert_eq!(2, selected_tree.root().props().interaction.item_count);
    assert!(missing_tree.root().props().interaction.has_selection);
    assert_eq!(0, missing_tree.root().props().interaction.selected_index);
    assert_eq!(1, missing_tree.root().props().interaction.item_count);
}

#[test]
fn apply_fix_and_bulk_apply_emit_typed_events() {
    let mut list = DiagnosticsList::new("Diagnostics")
        .item(item_with_fix("error-a"))
        .item(item_without_fix("warning-a"));
    let fixed = list.apply_action(DiagnosticsListAction::ApplyFix(id("error-a")));
    let bulk = list.apply_action(DiagnosticsListAction::ConfirmBulkApply);

    assert!(matches!(
        fixed.as_slice(),
        [DiagnosticsListEvent::DiagnosticFixApplied { .. }]
    ));
    assert!(matches!(
        bulk.as_slice(),
        [DiagnosticsListEvent::BulkFixApplied { applied_ids, skipped_ids }]
            if applied_ids.len() == 1
                && skipped_ids == &vec![(id("warning-a"), BulkFixSkipReason::NoQuickfix)]
    ));
}

#[test]
fn bulk_apply_respects_current_filter() {
    let options = DiagnosticsListOptions {
        severity_filter: [DiagnosticSeverity::Error].into_iter().collect(),
        ..DiagnosticsListOptions::default()
    };
    let mut list = DiagnosticsList::new("Diagnostics")
        .option(options)
        .item(item_with_fix("error-a"))
        .item(
            item_without_fix("warning-a")
                .quickfix(DiagnosticAction::new("fix-warning", "Fix warning")),
        );
    let events = list.apply_action(DiagnosticsListAction::ConfirmBulkApply);

    assert!(matches!(
        events.as_slice(),
        [DiagnosticsListEvent::BulkFixApplied { applied_ids, skipped_ids }]
            if applied_ids == &vec![id("error-a")]
                && skipped_ids == &vec![(id("warning-a"), BulkFixSkipReason::FilteredOut)]
    ));
}

#[test]
fn empty_and_loading_slots_are_rendered_without_parent_state_conflict() {
    let empty = UiTree::new(
        DiagnosticsList::new("Diagnostics")
            .option(DiagnosticsListOptions {
                severity_filter: [DiagnosticSeverity::Hint].into_iter().collect(),
                ..DiagnosticsListOptions::default()
            })
            .item(item_with_fix("error-a"))
            .empty_slot(Text::new("No diagnostics")),
    );
    let loading = UiTree::new(
        DiagnosticsList::new("Diagnostics")
            .loading(true)
            .loading_slot(Text::new("Loading")),
    );

    assert_eq!("No diagnostics", empty.root().children()[0].props().label);
    assert_eq!("Loading", loading.root().children()[0].props().label);
    assert_ne!(
        empty.root().props().state_id,
        empty.root().children()[0].props().state_id
    );

    let default_empty = UiTree::new(DiagnosticsList::new("Default empty"));
    assert!(default_empty.root().children().is_empty());
}

#[test]
fn keyboard_f8_and_space_follow_problems_panel_convention() {
    let mut list = DiagnosticsList::new("Diagnostics")
        .item(item_with_fix("error-a"))
        .item(item_without_fix("warning-a"));
    let selected = list.apply_action(DiagnosticsListAction::Keyboard(DiagnosticKeyboardInput::F8));
    let applied = list.apply_action(DiagnosticsListAction::Keyboard(
        DiagnosticKeyboardInput::Space,
    ));

    assert!(matches!(
        selected.as_slice(),
        [DiagnosticsListEvent::DiagnosticSelected { id }] if id.as_str() == "error-a"
    ));
    assert!(matches!(
        applied.as_slice(),
        [DiagnosticsListEvent::DiagnosticFixApplied { id }] if id.as_str() == "error-a"
    ));
}

pub(super) fn item_without_fix(id: &str) -> DiagnosticItem {
    DiagnosticItem::new(
        id,
        DiagnosticSeverity::Warning,
        "Unused variable",
        DiagnosticLocation::new("src/main.rs", 7, 4),
    )
    .source("clippy")
}

pub(super) fn id(value: &str) -> katana_ui_core::molecule::DiagnosticId {
    katana_ui_core::molecule::DiagnosticId::new(value)
}
