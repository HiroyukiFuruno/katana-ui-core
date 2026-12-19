use katana_ui_core::interaction::placement::{Rect, Size};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeContractViolation, CommandChromeDropdown,
    CommandChromeDropdownCloseReason, CommandChromeDropdownItem, CommandChromeDropdownKey,
    CommandChromeDropdownLayout, CommandChromeDropdownTrigger, CommandChromeToolbar,
    CommandChromeToolbarAction, CommandChromeToolbarEvent, FloatingCommandToolbar,
    FloatingCommandToolbarAction, FloatingCommandToolbarCloseReason, FloatingCommandToolbarEvent,
    FloatingCommandToolbarLayout,
};

use katana_ui_core::molecule::toolbar::SplitAction;

#[test]
fn split_secondary_preserves_primary_command_and_escape_closes_only_dropdown() {
    let mut toolbar = CommandChromeToolbar::new().action(
        CommandChromeAction::new("insert", "Insert")
            .split(SplitAction::new(Default::default(), Default::default()))
            .dropdown(
                CommandChromeDropdown::new(CommandChromeDropdownTrigger::SplitSecondary)
                    .item(CommandChromeDropdownItem::new("table", "Table")),
            ),
    );
    let _ = toolbar.apply_action(CommandChromeToolbarAction::update_dropdown_layout(
        "insert",
        menu_layout(),
    ));

    assert_eq!(
        vec![CommandChromeToolbarEvent::CommandActivated {
            action_id: "insert".into(),
        }],
        toolbar.apply_action(CommandChromeToolbarAction::activate("insert"))
    );
    let open_events =
        toolbar.apply_action(CommandChromeToolbarAction::open_split_dropdown("insert"));
    assert!(matches!(
        open_events.first(),
        Some(CommandChromeToolbarEvent::DropdownOpened { action_id, .. }) if action_id.as_str() == "insert"
    ));
    assert_eq!(
        vec![CommandChromeToolbarEvent::DropdownClosed {
            action_id: "insert".into(),
            reason: CommandChromeDropdownCloseReason::Escape,
        }],
        toolbar.apply_action(CommandChromeToolbarAction::DropdownKeyboard {
            input: CommandChromeDropdownKey::Escape,
        })
    );
}

#[test]
fn empty_dropdown_is_a_typed_contract_violation_and_is_not_presented() {
    let mut toolbar = CommandChromeToolbar::new().action(
        CommandChromeAction::new("invalid", "Invalid").dropdown(CommandChromeDropdown::new(
            CommandChromeDropdownTrigger::Primary,
        )),
    );

    assert_eq!(
        vec![CommandChromeContractViolation::EmptyDropdownItems {
            action_id: "invalid".into(),
        }],
        toolbar.validate()
    );
    let _ = toolbar.apply_action(CommandChromeToolbarAction::update_dropdown_layout(
        "invalid",
        menu_layout(),
    ));
    assert!(
        toolbar
            .apply_action(CommandChromeToolbarAction::activate("invalid"))
            .is_empty()
    );
    assert!(toolbar.open_dropdown_model().is_none());
}

#[path = "command_chrome_dropdown_contract/menu_only_toolbar.rs"]
mod menu_only_toolbar;
use menu_only_toolbar::menu_layout;
