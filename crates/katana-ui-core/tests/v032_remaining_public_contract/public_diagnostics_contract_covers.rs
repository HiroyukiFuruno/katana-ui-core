use super::*;

#[test]
fn public_diagnostics_contract_covers_empty_scope_and_keyboard_boundaries() {
    let fixed = DiagnosticItem::new(
        "error",
        DiagnosticSeverity::Error,
        "error",
        DiagnosticLocation::new("main.rs", 1, 1),
    )
    .quickfix(DiagnosticAction::new("fix", "Fix"))
    .scope("one");
    let warning = DiagnosticItem::new(
        "warning",
        DiagnosticSeverity::Warning,
        "warning",
        DiagnosticLocation::new("main.rs", 2, 1),
    )
    .scope("two");
    let mut list = DiagnosticsList::new("Diagnostics")
        .scope("one", "One", "Scope one")
        .scope("two", "Two", "Scope two")
        .item(fixed)
        .item(warning);
    let scopes = list.render_snapshot().scopes;
    let first_scope = scopes[0].key.clone();
    let second_scope = scopes[1].key.clone();

    let mut boundary_list = DiagnosticsList::new("Boundary diagnostics")
        .scope("one", "One", "Scope one")
        .scope("two", "Two", "Scope two");
    let missing_scope = DiagnosticsList::new("Other diagnostics")
        .scope("missing", "Missing", "Missing scope")
        .render_snapshot()
        .scopes[0]
        .key
        .clone();
    assert!(
        boundary_list
            .apply_action(DiagnosticsListAction::SelectScope(missing_scope))
            .is_empty()
    );
    assert!(matches!(
        boundary_list
            .apply_action(DiagnosticsListAction::Keyboard(
                DiagnosticKeyboardInput::ScopePrevious,
            ))
            .as_slice(),
        [DiagnosticsListEvent::ScopeSelected { scope_key }] if scope_key.as_str() == "two"
    ));

    for action in [
        DiagnosticsListAction::SetGroupBy(DiagnosticsGroupBy::Severity),
        DiagnosticsListAction::SetSortBy(DiagnosticsSortBy::Severity),
        DiagnosticsListAction::SetSeverityFilter(
            [DiagnosticSeverity::Error, DiagnosticSeverity::Warning]
                .into_iter()
                .collect(),
        ),
    ] {
        assert_eq!(
            list.apply_action(action),
            vec![DiagnosticsListEvent::FilterChanged]
        );
    }

    assert!(matches!(
        list.apply_action(DiagnosticsListAction::SelectScope(second_scope.clone()))
            .as_slice(),
        [DiagnosticsListEvent::ScopeSelected { .. }]
    ));
    assert!(
        list.apply_action(DiagnosticsListAction::SelectScope(second_scope))
            .is_empty()
    );

    assert!(matches!(
        list.apply_action(DiagnosticsListAction::Select(DiagnosticId::new("error")))
            .as_slice(),
        [DiagnosticsListEvent::DiagnosticSelected { .. }]
    ));
    assert!(matches!(
        list.apply_action(DiagnosticsListAction::ToggleFixPreview(DiagnosticId::new(
            "error"
        )))
        .as_slice(),
        [DiagnosticsListEvent::DiagnosticFixPreviewToggled { expanded: true, .. }]
    ));
    for input in [
        DiagnosticKeyboardInput::ArrowLeft,
        DiagnosticKeyboardInput::Enter,
        DiagnosticKeyboardInput::Space,
    ] {
        assert!(
            list.apply_action(DiagnosticsListAction::Keyboard(input))
                .is_empty(),
            "hidden retained selection must not activate from {input:?}"
        );
    }

    assert!(matches!(
        list.apply_action(DiagnosticsListAction::SelectScope(first_scope))
            .as_slice(),
        [DiagnosticsListEvent::ScopeSelected { .. }]
    ));
    assert!(matches!(
        list.apply_action(DiagnosticsListAction::Keyboard(
            DiagnosticKeyboardInput::ArrowLeft
        ))
        .as_slice(),
        [DiagnosticsListEvent::DiagnosticFixPreviewToggled {
            expanded: false,
            ..
        }]
    ));
    assert!(matches!(
        list.apply_action(DiagnosticsListAction::Keyboard(
            DiagnosticKeyboardInput::Enter
        ))
        .as_slice(),
        [DiagnosticsListEvent::NavigateRequested { .. }]
    ));
    assert!(matches!(
        list.apply_action(DiagnosticsListAction::Keyboard(
            DiagnosticKeyboardInput::Space
        ))
        .as_slice(),
        [DiagnosticsListEvent::DiagnosticFixApplied { .. }]
    ));

    for input in [
        DiagnosticKeyboardInput::ArrowUp,
        DiagnosticKeyboardInput::ArrowDown,
        DiagnosticKeyboardInput::ArrowRight,
        DiagnosticKeyboardInput::F8,
        DiagnosticKeyboardInput::ShiftF8,
        DiagnosticKeyboardInput::ScopeNext,
        DiagnosticKeyboardInput::ScopePrevious,
    ] {
        let events = list.apply_action(DiagnosticsListAction::Keyboard(input));
        assert!(events.len() <= 1);
    }

    assert!(
        list.apply_action(DiagnosticsListAction::ApplyFix(DiagnosticId::new(
            "missing"
        )))
        .is_empty()
    );
    assert_eq!(
        list.apply_action(DiagnosticsListAction::OpenBulkPreview),
        vec![DiagnosticsListEvent::BulkFixPreviewOpened]
    );
    assert!(matches!(
        list.apply_action(DiagnosticsListAction::ConfirmBulkApply)
            .as_slice(),
        [DiagnosticsListEvent::BulkFixApplied { .. }]
    ));

    list.set_scopes(Vec::new());
    assert!(list.render_snapshot().state.selected_scope_key.is_none());
    for input in [
        DiagnosticKeyboardInput::ArrowUp,
        DiagnosticKeyboardInput::ArrowDown,
        DiagnosticKeyboardInput::ArrowLeft,
        DiagnosticKeyboardInput::ArrowRight,
        DiagnosticKeyboardInput::Enter,
        DiagnosticKeyboardInput::Space,
        DiagnosticKeyboardInput::F8,
        DiagnosticKeyboardInput::ShiftF8,
        DiagnosticKeyboardInput::ScopeNext,
        DiagnosticKeyboardInput::ScopePrevious,
    ] {
        let _events =
            DiagnosticsList::new("Empty").apply_action(DiagnosticsListAction::Keyboard(input));
    }
}
