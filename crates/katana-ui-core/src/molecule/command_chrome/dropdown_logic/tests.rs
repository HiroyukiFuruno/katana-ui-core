use super::*;

use crate::interaction::placement::{Rect, Size};

use crate::molecule::command_chrome::{
    CommandChromeAction, CommandChromeDropdownItem, CommandChromeDropdownTrigger,
};

#[test]
fn dropdown_switching_missing_models_and_disabled_items_fail_closed() {
    let mut toolbar = CommandChromeToolbar::new()
        .action(
            CommandChromeAction::new("first", "First")
                .dropdown(dropdown(CommandChromeDropdownTrigger::Primary, false)),
        )
        .action(
            CommandChromeAction::new("second", "Second")
                .dropdown(dropdown(CommandChromeDropdownTrigger::Primary, false)),
        )
        .action(
            CommandChromeAction::new("all-disabled", "All disabled")
                .dropdown(dropdown(CommandChromeDropdownTrigger::Primary, true)),
        );
    for (index, id) in ["first", "second", "all-disabled"].into_iter().enumerate() {
        toolbar.update_dropdown_layout(id.into(), layout(index as i32 * 20));
    }
    assert!(toolbar.open_primary_dropdown(&"first".into()).is_some());
    let switched = toolbar.open_primary_dropdown(&"second".into());
    assert!(matches!(
        switched.as_ref().and_then(|events| events.first()),
        Some(CommandChromeToolbarEvent::DropdownClosed { .. })
    ));

    toolbar.open_dropdown = Some(CommandChromeOpenDropdown::new(
        "missing".into(),
        layout(0),
        Some(0),
    ));
    assert!(
        toolbar
            .select_dropdown_item(&"missing".into(), &"enabled".into())
            .is_empty()
    );
    assert!(
        toolbar
            .apply_dropdown_key(CommandChromeDropdownKey::ArrowDown)
            .is_empty()
    );

    toolbar.open_dropdown = Some(CommandChromeOpenDropdown::new(
        "all-disabled".into(),
        layout(0),
        None,
    ));
    assert!(
        toolbar
            .apply_dropdown_key(CommandChromeDropdownKey::ArrowDown)
            .is_empty()
    );
}

#[test]
fn dropdown_navigation_with_single_enabled_item_covers_noop_focus_move_path() {
    let mut toolbar = CommandChromeToolbar::new().action(
        CommandChromeAction::new("single", "Single").dropdown(
            CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary)
                .item(CommandChromeDropdownItem::new("only", "Only")),
        ),
    );
    toolbar.update_dropdown_layout("single".into(), layout(1));

    assert!(toolbar.open_primary_dropdown(&"single".into()).is_some());
    assert_eq!(
        0,
        toolbar
            .apply_dropdown_key(CommandChromeDropdownKey::ArrowDown)
            .len()
    );
    assert_eq!(
        0,
        toolbar
            .apply_dropdown_key(CommandChromeDropdownKey::Home)
            .len()
    );
}

#[test]
fn dropdown_open_reopen_reuses_existing_entry_with_no_duplicate_focus_change() {
    let mut toolbar = CommandChromeToolbar::new().action(
        CommandChromeAction::new("menu", "Menu").dropdown(
            CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary)
                .item(CommandChromeDropdownItem::new("item", "Item")),
        ),
    );
    toolbar.update_dropdown_layout("menu".into(), layout(0));

    let first_open = toolbar.open_primary_dropdown(&"menu".into());
    assert_eq!(Some(2), first_open.as_ref().map(Vec::len));

    let second_open = toolbar.open_primary_dropdown(&"menu".into());
    assert!(
        second_open
            .as_ref()
            .is_some_and(|events| !events.is_empty())
    );
    assert_eq!(
        first_open.as_ref().and_then(|events| events.last()),
        second_open.as_ref().and_then(|events| events.last()),
        "reopening same action should avoid explicit dropdown-close event"
    );
}

#[path = "tests/dropdown_layout_closed.rs"]
mod dropdown_layout_closed;
use dropdown_layout_closed::{dropdown, layout};
