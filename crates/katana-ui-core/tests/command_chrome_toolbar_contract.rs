use katana_ui_core::interaction::placement::{Rect, Size};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeContractViolation, CommandChromeDisplayMode,
    CommandChromeDropdown, CommandChromeDropdownItem, CommandChromeDropdownLayout,
    CommandChromeDropdownTrigger, CommandChromeMeasuredAction, CommandChromeToolbar,
    CommandChromeToolbarAction, CommandChromeToolbarEvent, CommandChromeToolbarPresentation,
};

use katana_ui_core::molecule::toolbar::{
    KeyCombo, SplitAction, SplitActionPart, ToolbarKeyboardInput, ToolbarPlacementRequest,
    ToolbarPriority, ToolbarStrategy,
};

use katana_ui_core::render_model::UiIconProps;

#[test]
fn disabled_split_primary_never_emits_command_while_enabled_dropdown_emits_only_dropdown() {
    let action = CommandChromeAction::new("format", "Format")
        .icon(icon())
        .tooltip("Format")
        .split(SplitAction::new(
            SplitActionPart::new().disabled(true),
            SplitActionPart::new(),
        ));
    let mut toolbar = icon_toolbar().action(action);

    assert!(
        toolbar
            .apply_action(CommandChromeToolbarAction::activate("format"))
            .is_empty()
    );
    assert_eq!(
        vec![CommandChromeToolbarEvent::SplitDropdownOpened {
            action_id: "format".into(),
            placement: ToolbarPlacementRequest::Menu,
        }],
        toolbar.apply_action(CommandChromeToolbarAction::open_split_dropdown("format"))
    );
}

#[test]
fn keyboard_navigation_uses_existing_toolbar_state_and_never_activates_disabled_action() {
    let mut toolbar = icon_toolbar()
        .action(action("bold", 10))
        .action(action("italic", 10).disabled(true));

    assert_eq!(
        vec![CommandChromeToolbarEvent::FocusChanged {
            action_id: "bold".into(),
        }],
        toolbar.apply_action(CommandChromeToolbarAction::Keyboard {
            input: ToolbarKeyboardInput::Home,
        })
    );
    assert_eq!(
        vec![
            CommandChromeToolbarEvent::FocusChanged {
                action_id: "bold".into(),
            },
            CommandChromeToolbarEvent::CommandActivated {
                action_id: "bold".into(),
            },
        ],
        toolbar.apply_action(CommandChromeToolbarAction::Keyboard {
            input: ToolbarKeyboardInput::Enter,
        })
    );
    assert_eq!(
        vec![CommandChromeToolbarEvent::FocusChanged {
            action_id: "italic".into(),
        }],
        toolbar.apply_action(CommandChromeToolbarAction::Keyboard {
            input: ToolbarKeyboardInput::ArrowRight,
        })
    );
    assert_eq!(
        vec![CommandChromeToolbarEvent::FocusChanged {
            action_id: "italic".into(),
        }],
        toolbar.apply_action(CommandChromeToolbarAction::Keyboard {
            input: ToolbarKeyboardInput::Space,
        })
    );
}

#[path = "command_chrome_toolbar_contract/icon_toolbar_only.rs"]
mod icon_toolbar_only;
use icon_toolbar_only::{action, icon, icon_toolbar};

#[path = "command_chrome_toolbar_contract/controlled_presentation_without.rs"]
mod controlled_presentation_without;
