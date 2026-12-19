use katana_ui_core::interaction::{
    UiGestureSurface, UiSurfaceGestureCapabilities, UiSurfaceGestureCommand,
    UiSurfaceGestureController, UiSurfaceGestureInput, UiSurfaceGestureOverride, UiSurfacePoint,
};

use katana_ui_core::molecule::structured::{
    DiagnosticAction, DiagnosticId, DiagnosticItem, DiagnosticKeyboardInput, DiagnosticLocation,
    DiagnosticSeverity, DiagnosticsGroupBy, DiagnosticsList, DiagnosticsListAction,
    DiagnosticsListEvent, DiagnosticsSortBy, SourceAddressAction, SourceAddressEntry,
    SourceAddressEvent, SourceAddressPresentation, SourceAddressStrip,
};

use katana_ui_core::molecule::toolbar::{
    ToolbarKeyboardInput, ToolbarKeyboardNavigator, ToolbarKeyboardResult,
};

use katana_ui_core::render_model::{UiRect, UiStateId};

use std::cell::Cell;

#[test]
fn public_toolbar_keyboard_navigation_covers_all_keys_and_boundaries() {
    let cases = [
        (
            ToolbarKeyboardInput::ArrowLeft,
            ToolbarKeyboardResult::new(Some(0), None),
        ),
        (
            ToolbarKeyboardInput::ArrowUp,
            ToolbarKeyboardResult::new(Some(0), None),
        ),
        (
            ToolbarKeyboardInput::ArrowRight,
            ToolbarKeyboardResult::new(Some(2), None),
        ),
        (
            ToolbarKeyboardInput::ArrowDown,
            ToolbarKeyboardResult::new(Some(2), None),
        ),
        (
            ToolbarKeyboardInput::Home,
            ToolbarKeyboardResult::new(Some(0), None),
        ),
        (
            ToolbarKeyboardInput::End,
            ToolbarKeyboardResult::new(Some(2), None),
        ),
        (
            ToolbarKeyboardInput::Enter,
            ToolbarKeyboardResult::new(Some(1), Some(1)),
        ),
        (
            ToolbarKeyboardInput::Space,
            ToolbarKeyboardResult::new(Some(1), Some(1)),
        ),
        (
            ToolbarKeyboardInput::Escape,
            ToolbarKeyboardResult::new(Some(1), None),
        ),
    ];
    for (input, expected) in cases {
        assert_eq!(ToolbarKeyboardNavigator::apply(Some(1), 3, input), expected);
    }
    assert_eq!(
        ToolbarKeyboardNavigator::apply(Some(99), 3, ToolbarKeyboardInput::End),
        ToolbarKeyboardResult::new(Some(2), None)
    );
    assert_eq!(
        ToolbarKeyboardNavigator::apply(None, 0, ToolbarKeyboardInput::Enter),
        ToolbarKeyboardResult::new(None, None)
    );
}

#[path = "v032_remaining_public_contract/public_source_address_contract.rs"]
mod public_source_address_contract;

#[path = "v032_remaining_public_contract/public_gesture_controller_exercises.rs"]
mod public_gesture_controller_exercises;

#[path = "v032_remaining_public_contract/public_diagnostics_contract_covers.rs"]
mod public_diagnostics_contract_covers;
