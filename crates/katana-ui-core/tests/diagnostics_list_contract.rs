use katana_ui_core::atom::Text;

use katana_ui_core::molecule::{
    BulkFixSkipReason, CodeDiff, CodeDiffLine, CodeDiffLineKind, DiagnosticAction,
    DiagnosticFixPreview, DiagnosticItem, DiagnosticKeyboardInput, DiagnosticLocation,
    DiagnosticSeverity, DiagnosticsGroupBy, DiagnosticsList, DiagnosticsListAction,
    DiagnosticsListEvent, DiagnosticsListOptions, DiagnosticsListPlanner, DiagnosticsSortBy,
    ModalOverlay,
};

use katana_ui_core::render_model::{UiNodeKind, UiTree};

#[test]
fn diagnostics_filter_preview_empty_and_navigation_boundaries_are_explicit() {
    let mut list = DiagnosticsList::new("Diagnostics")
        .item(item_with_fix("error-a"))
        .item(item_with_fix("error-b"));

    for action in [
        DiagnosticsListAction::SetGroupBy(DiagnosticsGroupBy::Source),
        DiagnosticsListAction::SetSortBy(DiagnosticsSortBy::Location),
        DiagnosticsListAction::SetSeverityFilter([DiagnosticSeverity::Error].into_iter().collect()),
    ] {
        assert_eq!(
            vec![DiagnosticsListEvent::FilterChanged],
            list.apply_action(action)
        );
    }
    let options = list.render_snapshot().options;
    assert_eq!(options.group_by, DiagnosticsGroupBy::Source);
    assert_eq!(options.sort_by, DiagnosticsSortBy::Location);
    assert_eq!(
        options.severity_filter,
        [DiagnosticSeverity::Error].into_iter().collect()
    );

    assert!(matches!(
        list.apply_action(DiagnosticsListAction::ToggleFixPreview(id("error-a")))
            .as_slice(),
        [DiagnosticsListEvent::DiagnosticFixPreviewToggled { expanded: true, .. }]
    ));
    assert!(matches!(
        list.apply_action(DiagnosticsListAction::ToggleFixPreview(id("error-a")))
            .as_slice(),
        [DiagnosticsListEvent::DiagnosticFixPreviewToggled {
            expanded: false,
            ..
        }]
    ));

    let mut empty = DiagnosticsList::new("Empty");
    for input in [
        DiagnosticKeyboardInput::ArrowDown,
        DiagnosticKeyboardInput::F8,
        DiagnosticKeyboardInput::Space,
        DiagnosticKeyboardInput::Enter,
        DiagnosticKeyboardInput::ArrowRight,
        DiagnosticKeyboardInput::ArrowLeft,
    ] {
        assert!(
            empty
                .apply_action(DiagnosticsListAction::Keyboard(input))
                .is_empty()
        );
    }

    list.apply_action(DiagnosticsListAction::Select(id("error-b")));
    assert!(
        list.apply_action(DiagnosticsListAction::Keyboard(
            DiagnosticKeyboardInput::ArrowLeft
        ))
        .is_empty()
    );
    assert!(matches!(
        list.apply_action(DiagnosticsListAction::Keyboard(
            DiagnosticKeyboardInput::ArrowDown
        ))
        .as_slice(),
        [DiagnosticsListEvent::DiagnosticSelected { id }] if id.as_str() == "error-a"
    ));
    assert!(matches!(
        list.apply_action(DiagnosticsListAction::Keyboard(
            DiagnosticKeyboardInput::ArrowUp
        ))
        .as_slice(),
        [DiagnosticsListEvent::DiagnosticSelected { id }] if id.as_str() == "error-b"
    ));

    let no_wrap = DiagnosticsListOptions {
        wrap_error_navigation: false,
        ..DiagnosticsListOptions::default()
    };
    let mut bounded = DiagnosticsList::new("Bounded")
        .option(no_wrap)
        .item(item_with_fix("error-a"))
        .item(item_with_fix("error-b"));
    bounded.apply_action(DiagnosticsListAction::Select(id("error-b")));
    assert!(
        bounded
            .apply_action(DiagnosticsListAction::Keyboard(
                DiagnosticKeyboardInput::ArrowDown
            ))
            .is_empty()
    );
    bounded.apply_action(DiagnosticsListAction::Select(id("error-a")));
    assert!(
        bounded
            .apply_action(DiagnosticsListAction::Keyboard(
                DiagnosticKeyboardInput::ArrowUp
            ))
            .is_empty()
    );
}

#[path = "diagnostics_list_contract/preview_renders.rs"]
mod preview_renders;

#[path = "diagnostics_list_contract/rendered_apply_bulk.rs"]
mod rendered_apply_bulk;
use rendered_apply_bulk::{id, item_without_fix};

#[path = "diagnostics_list_contract/groups_source_typed.rs"]
mod groups_source_typed;
use groups_source_typed::item_with_fix;
