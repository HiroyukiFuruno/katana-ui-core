use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::{
    UiAction, UiGestureSurface, UiSurfaceGestureCapabilities, UiSurfaceGestureCommand,
    UiSurfaceGestureController, UiSurfaceGestureInput, UiSurfaceGestureOverride,
    UiSurfaceHostEvent, UiSurfacePoint,
};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeMeasuredAction, CommandChromeToolbar,
};

use katana_ui_core::molecule::structured::{
    DiagnosticAction, DiagnosticId, DiagnosticItem, DiagnosticKeyboardInput, DiagnosticLocation,
    DiagnosticSeverity, DiagnosticsGroupBy, DiagnosticsList, DiagnosticsListAction,
    DiagnosticsListEvent, DiagnosticsListOptions, DiagnosticsSortBy, SourceAddressAction,
    SourceAddressEntry, SourceAddressEvent, SourceAddressPresentation, SourceAddressStrip,
};

use katana_ui_core::molecule::toolbar::{ToolbarPriority, ToolbarStrategy};

use katana_ui_core::render_model::{UiNodeKind, UiRect, UiStateId};

use katana_ui_core::widget::molecules::{
    ChoiceItem, ComboBox, ContextMenu, ContextMenuAction, ContextMenuAnchor, ContextMenuEvent,
    ContextMenuItem, GenericGrid, GridCellContent, GridCoordinate, GridTrackSizeProvider,
    GridViewport, ModalOverlay, SearchBox, SelectBox,
};

use kuc_consumer_app::{ConsumerApp, root_kind};

use std::collections::BTreeSet;

use std::process::Command;

#[test]
fn public_diagnostics_list_contract_drives_scope_navigation_fix_and_bulk_events() {
    let mut list = DiagnosticsList::new("Diagnostics");
    let mut filter = BTreeSet::new();
    filter.insert(DiagnosticSeverity::Warning);
    list = list
        .scope("a", "Alpha", "scope alpha")
        .scope("b", "Beta", "scope beta")
        .option(DiagnosticsListOptions {
            severity_filter: filter,
            ..Default::default()
        })
        .item(
            DiagnosticItem::new(
                "d1",
                DiagnosticSeverity::Error,
                "first error",
                DiagnosticLocation::new("main.rs", 10, 3),
            )
            .quickfix(DiagnosticAction::new("fix", "Fix it"))
            .scope("a"),
        )
        .item(
            DiagnosticItem::new(
                "d2",
                DiagnosticSeverity::Error,
                "second error",
                DiagnosticLocation::new("main.rs", 20, 7),
            )
            .quickfix(DiagnosticAction::new("fix", "Fix it"))
            .scope("b"),
        );

    assert_eq!(
        list.apply_action(DiagnosticsListAction::SetGroupBy(
            DiagnosticsGroupBy::Severity
        )),
        vec![DiagnosticsListEvent::FilterChanged]
    );
    assert_eq!(
        list.apply_action(DiagnosticsListAction::SetSortBy(
            DiagnosticsSortBy::Severity
        )),
        vec![DiagnosticsListEvent::FilterChanged]
    );

    let scope_next = list.apply_action(DiagnosticsListAction::Keyboard(
        DiagnosticKeyboardInput::ScopeNext,
    ));
    assert!(matches!(
        scope_next.as_slice(),
        [DiagnosticsListEvent::ScopeSelected { .. }]
    ));

    assert_eq!(
        list.apply_action(DiagnosticsListAction::ApplyFix(DiagnosticId::new("d1"))),
        vec![DiagnosticsListEvent::DiagnosticFixApplied {
            id: DiagnosticId::new("d1")
        }]
    );

    assert_eq!(
        list.apply_action(DiagnosticsListAction::OpenBulkPreview),
        vec![DiagnosticsListEvent::BulkFixPreviewOpened]
    );
}

#[path = "generic_public_contract/contract_public.rs"]
mod contract_public;

#[path = "generic_public_contract/consumer_contract_gesture.rs"]
mod consumer_contract_gesture;

#[path = "generic_public_contract/public_consumer_controls.rs"]
mod public_consumer_controls;
