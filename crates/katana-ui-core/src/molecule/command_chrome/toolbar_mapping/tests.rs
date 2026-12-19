use super::*;

use crate::interaction::placement::{Rect, Size};

use crate::molecule::toolbar::{
    KeyCombo, ToolbarActionId, ToolbarContractViolation, ToolbarEvent, ToolbarFocusState,
    ToolbarGroupId, ToolbarKeyInput, ToolbarKeyboardInput, ToolbarPlacementRequest,
};

fn assert_dropdown_key_mapping() {
    for (input, expected) in [
        (
            ToolbarKeyboardInput::ArrowUp,
            Some(CommandChromeDropdownKey::ArrowUp),
        ),
        (
            ToolbarKeyboardInput::ArrowDown,
            Some(CommandChromeDropdownKey::ArrowDown),
        ),
        (
            ToolbarKeyboardInput::Home,
            Some(CommandChromeDropdownKey::Home),
        ),
        (
            ToolbarKeyboardInput::End,
            Some(CommandChromeDropdownKey::End),
        ),
        (
            ToolbarKeyboardInput::Space,
            Some(CommandChromeDropdownKey::Space),
        ),
        (
            ToolbarKeyboardInput::Enter,
            Some(CommandChromeDropdownKey::Enter),
        ),
        (
            ToolbarKeyboardInput::Escape,
            Some(CommandChromeDropdownKey::Escape),
        ),
        (ToolbarKeyboardInput::ArrowLeft, None),
        (ToolbarKeyboardInput::ArrowRight, None),
    ] {
        assert_eq!(expected, dropdown_key(input));
    }
}

#[test]
fn maps_all_toolbar_action_variants_to_expected_targets() {
    let action_id: ToolbarActionId = "format".into();
    assert!(
        to_toolbar_action(CommandChromeToolbarAction::DismissDropdown {
            reason: crate::molecule::command_chrome::CommandChromeDropdownCloseReason::Escape
        })
        .is_none()
    );
    assert!(
        to_toolbar_action(CommandChromeToolbarAction::SelectDropdownItem {
            action_id: action_id.clone(),
            item_id: "item".into()
        })
        .is_none()
    );
    assert!(
        to_toolbar_action(CommandChromeToolbarAction::DropdownKeyboard {
            input: CommandChromeDropdownKey::Enter
        })
        .is_none()
    );
    assert!(
        to_toolbar_action(CommandChromeToolbarAction::TriggerAccelerator {
            input: ToolbarKeyInput::new("c"),
            focus: ToolbarFocusState::new("test")
        })
        .is_none()
    );
    assert!(
        to_toolbar_action(CommandChromeToolbarAction::Keyboard {
            input: ToolbarKeyboardInput::Enter
        })
        .is_none()
    );
}

#[path = "tests/maps_toolbar_actions.rs"]
mod maps_toolbar_actions;
