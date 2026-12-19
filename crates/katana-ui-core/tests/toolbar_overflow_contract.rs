use katana_ui_core::interaction::placement::{AnchorKind, Placement, PlacementRequest, Rect, Size};

use katana_ui_core::molecule::toolbar::{
    KeyCombo, KeyModifier, MeasuredToolbarAction, SplitAction, SplitActionPart, ToolbarAction,
    ToolbarContractViolation, ToolbarDensity, ToolbarDisplayMode, ToolbarEvent, ToolbarFocusState,
    ToolbarGroup, ToolbarGroupId, ToolbarGroupLayout, ToolbarInteractionAction, ToolbarKeyInput,
    ToolbarKeyboardInput, ToolbarKeyboardNavigator, ToolbarOptions, ToolbarOverflowInput,
    ToolbarOverflowPlanner, ToolbarPlacementRequest, ToolbarPriority, ToolbarState,
    ToolbarStrategy,
};

use katana_ui_core::molecule::{ContextMenuAnchor, ContextMenuRect};

#[test]
fn accelerator_fires_command_without_moving_focus() {
    let actions = vec![
        ToolbarAction::new("save", "Save").accelerator(KeyCombo::command_or_control("s")),
        ToolbarAction::new("delete", "Delete")
            .accelerator(KeyCombo::command_or_control("backspace"))
            .disabled(true),
    ];
    let input = ToolbarKeyInput::new("s").command_or_control();
    let focus = ToolbarFocusState::new("editor-body");

    let result = ToolbarState::new(ToolbarDisplayMode::IconLeading).trigger_accelerator(
        &actions,
        &input,
        focus.clone(),
    );

    assert_eq!(&focus, result.focus_before());
    assert_eq!(&focus, result.focus_after());
    assert_eq!(
        vec![
            ToolbarEvent::AcceleratorTriggered {
                action_id: "save".into(),
                combo: KeyCombo::command_or_control("s"),
            },
            ToolbarEvent::Command {
                action_id: "save".into(),
            },
        ],
        result.events()
    );

    let disabled = ToolbarState::new(ToolbarDisplayMode::IconLeading).trigger_accelerator(
        &actions,
        &ToolbarKeyInput::new("backspace").command_or_control(),
        focus,
    );
    assert!(disabled.events().is_empty());
}

#[test]
fn keyboard_navigation_moves_and_activates_without_layout_state() {
    assert_eq!(
        Some(0),
        ToolbarKeyboardNavigator::apply(Some(0), 4, ToolbarKeyboardInput::ArrowLeft)
            .focused_index()
    );
    assert_eq!(
        Some(2),
        ToolbarKeyboardNavigator::apply(Some(1), 4, ToolbarKeyboardInput::ArrowRight)
            .focused_index()
    );
    assert_eq!(
        Some(0),
        ToolbarKeyboardNavigator::apply(Some(2), 4, ToolbarKeyboardInput::Home).focused_index()
    );
    assert_eq!(
        Some(3),
        ToolbarKeyboardNavigator::apply(Some(0), 4, ToolbarKeyboardInput::End).focused_index()
    );
    assert_eq!(
        Some(3),
        ToolbarKeyboardNavigator::apply(Some(3), 4, ToolbarKeyboardInput::Space).activated_index()
    );
    assert_eq!(
        None,
        ToolbarKeyboardNavigator::apply(None, 0, ToolbarKeyboardInput::Enter).focused_index()
    );
}

#[path = "toolbar_overflow_contract/action_disabled_split.rs"]
mod action_disabled_split;

#[path = "toolbar_overflow_contract/overflow_toolbar_menu.rs"]
mod overflow_toolbar_menu;
