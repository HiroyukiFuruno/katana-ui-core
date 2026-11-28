use katana_ui_core::molecule::{
    DiagnosticAction, DiagnosticId, DiagnosticItem, DiagnosticKeyboardInput, DiagnosticLocation,
    DiagnosticSeverity, DiagnosticsGroupBy, DiagnosticsList, DiagnosticsListAction as Action,
    DiagnosticsListEvent as Event, DiagnosticsListOptions,
};

fn list() -> DiagnosticsList {
    DiagnosticsList::new("diagnostics")
        .option(DiagnosticsListOptions {
            group_by: DiagnosticsGroupBy::Source,
            navigate_on_activation: true,
            ..DiagnosticsListOptions::default()
        })
        .item(
            DiagnosticItem::new(
                "a",
                DiagnosticSeverity::Error,
                "first",
                DiagnosticLocation::new("opaque-a", 1, 1),
            )
            .source("group-a")
            .quickfix(DiagnosticAction::new("fix-a", "fix"))
            .supplemental_action(DiagnosticAction::new("details-a", "details")),
        )
        .item(
            DiagnosticItem::new(
                "b",
                DiagnosticSeverity::Warning,
                "second",
                DiagnosticLocation::new("opaque-b", 2, 1),
            )
            .source("group-b"),
        )
}

#[test]
fn group_collapse_preserves_headers_and_excludes_hidden_keyboard_targets()
-> Result<(), &'static str> {
    let mut list = list();
    let a = DiagnosticId::new("a");
    let group_a = list
        .render_snapshot()
        .visible
        .groups
        .iter()
        .find(|group| group.key == "group-a")
        .ok_or("group a missing")?
        .id
        .clone();
    list.apply_action(Action::Select(a.clone()));
    assert_eq!(
        list.apply_action(Action::ToggleGroup(group_a.clone())),
        vec![Event::GroupExpansionChanged {
            key: group_a.clone(),
            expanded: false
        }]
    );
    let snapshot = list.render_snapshot();
    assert_eq!(snapshot.visible.groups.len(), 2);
    assert_eq!(snapshot.visible.visible_ids, vec![DiagnosticId::new("b")]);
    assert!(
        list.apply_action(Action::Keyboard(DiagnosticKeyboardInput::Enter))
            .is_empty()
    );
    assert!(list.apply_action(Action::Activate(a.clone())).is_empty());
    assert!(
        list.apply_action(Action::SupplementalAction {
            id: a.clone(),
            action_id: "details-a".into()
        })
        .is_empty()
    );
    assert!(
        list.apply_action(Action::ToggleGroup("missing".into()))
            .is_empty()
    );
    assert_eq!(list.apply_action(Action::CollapseVisibleGroups).len(), 1);
    assert!(list.apply_action(Action::CollapseVisibleGroups).is_empty());
    assert_eq!(list.apply_action(Action::ExpandVisibleGroups).len(), 2);
    assert!(list.apply_action(Action::ExpandVisibleGroups).is_empty());
    assert_eq!(list.render_snapshot().visible.visible_ids.len(), 2);
    assert_eq!(
        list.apply_action(Action::ToggleGroup(group_a.clone()))
            .len(),
        1
    );
    assert_eq!(
        list.apply_action(Action::ToggleGroup(group_a.clone()))
            .len(),
        1
    );
    Ok(())
}

#[test]
fn explicit_activation_navigation_and_supplemental_action_are_distinct() {
    let mut list = list();
    let a = DiagnosticId::new("a");
    assert_eq!(
        list.apply_action(Action::Select(a.clone())),
        vec![Event::DiagnosticSelected { id: a.clone() }]
    );
    assert_eq!(
        list.apply_action(Action::Activate(a.clone())),
        vec![
            Event::DiagnosticSelected { id: a.clone() },
            Event::NavigateRequested { id: a.clone() }
        ]
    );
    assert_eq!(
        list.apply_action(Action::SupplementalAction {
            id: a.clone(),
            action_id: "details-a".into()
        }),
        vec![Event::SupplementalActionRequested {
            id: a.clone(),
            action_id: "details-a".into()
        }]
    );
    assert!(
        list.apply_action(Action::SupplementalAction {
            id: a.clone(),
            action_id: "stale".into()
        })
        .is_empty()
    );
    assert!(
        list.apply_action(Action::SupplementalAction {
            id: DiagnosticId::new("b"),
            action_id: "details-a".into()
        })
        .is_empty()
    );
    let mut legacy = DiagnosticsList::new("default").item(DiagnosticItem::new(
        "a",
        DiagnosticSeverity::Error,
        "first",
        DiagnosticLocation::new("opaque", 1, 1),
    ));
    assert_eq!(
        legacy.apply_action(Action::Activate(a.clone())),
        vec![Event::DiagnosticSelected { id: a }]
    );
}

#[test]
fn bulk_preview_cancellation_is_once_and_does_not_apply_fixes() {
    let mut list = list();
    assert!(list.apply_action(Action::CancelBulkPreview).is_empty());
    assert_eq!(
        list.apply_action(Action::OpenBulkPreview),
        vec![Event::BulkFixPreviewOpened]
    );
    assert!(list.render_snapshot().state.bulk_preview_open);
    assert_eq!(
        list.apply_action(Action::CancelBulkPreview),
        vec![Event::BulkFixPreviewCancelled]
    );
    assert!(!list.render_snapshot().state.bulk_preview_open);
    assert!(list.apply_action(Action::CancelBulkPreview).is_empty());
}
