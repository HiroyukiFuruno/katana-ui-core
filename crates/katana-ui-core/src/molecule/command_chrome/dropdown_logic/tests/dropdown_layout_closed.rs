use super::*;

pub(super) fn layout(x: i32) -> CommandChromeDropdownLayout {
    CommandChromeDropdownLayout::new(
        Rect::new(x, 0, 20, 20),
        Rect::new(0, 0, 200, 100),
        Size::new(80, 60),
    )
}

pub(super) fn dropdown(
    trigger: CommandChromeDropdownTrigger,
    disabled: bool,
) -> CommandChromeDropdown {
    CommandChromeDropdown::new(trigger)
        .item(CommandChromeDropdownItem::new("disabled", "Disabled").disabled(true))
        .item(CommandChromeDropdownItem::new("enabled", "Enabled").disabled(disabled))
        .item(CommandChromeDropdownItem::new("enabled-two", "Enabled two").disabled(disabled))
}

#[test]
fn dropdown_fail_closed_paths_and_keyboard_boundaries_are_total() {
    let mut toolbar = CommandChromeToolbar::new()
        .action(CommandChromeAction::new("plain", "Plain"))
        .action(
            CommandChromeAction::new("menu", "Menu")
                .dropdown(dropdown(CommandChromeDropdownTrigger::Primary, false)),
        );
    assert_closed_dropdown_rejects_actions(&mut toolbar);

    toolbar.update_dropdown_layout("menu".into(), layout(0));
    assert!(toolbar.open_primary_dropdown(&"menu".into()).is_some());
    assert!(
        toolbar
            .select_dropdown_item(&"other".into(), &"enabled".into())
            .is_empty()
    );
    assert!(
        toolbar
            .select_dropdown_item(&"menu".into(), &"disabled".into())
            .is_empty()
    );
    assert!(
        !toolbar
            .apply_dropdown_key(CommandChromeDropdownKey::End)
            .is_empty()
    );
    assert!(
        toolbar
            .apply_dropdown_key(CommandChromeDropdownKey::End)
            .is_empty()
    );
    assert!(
        !toolbar
            .apply_dropdown_key(CommandChromeDropdownKey::Enter)
            .is_empty()
    );
    assert!(
        toolbar
            .apply_dropdown_key(CommandChromeDropdownKey::Escape)
            .is_empty()
    );

    assert_focus_boundaries();
}

pub(super) fn assert_focus_boundaries() {
    assert_eq!(
        next_focus_index(&[1], Some(1), CommandChromeDropdownKey::Enter),
        None
    );
    assert_eq!(
        next_focus_index(&[1, 3], Some(1), CommandChromeDropdownKey::ArrowUp),
        Some(3)
    );
    assert_eq!(
        next_focus_index(&[1, 3], Some(1), CommandChromeDropdownKey::ArrowDown),
        Some(3)
    );
    assert_eq!(
        next_focus_index(&[1, 3], Some(3), CommandChromeDropdownKey::Home),
        Some(1)
    );
}

pub(super) fn assert_closed_dropdown_rejects_actions(toolbar: &mut CommandChromeToolbar) {
    toolbar.update_dropdown_layout("missing".into(), layout(0));
    toolbar.update_dropdown_layout("plain".into(), layout(0));
    assert!(
        toolbar
            .select_dropdown_item(&"menu".into(), &"enabled".into())
            .is_empty()
    );
    assert!(
        toolbar
            .apply_dropdown_key(CommandChromeDropdownKey::ArrowDown)
            .is_empty()
    );
}

#[test]
fn trigger_and_layout_paths_cover_split_dropdown_and_layout_updates() {
    let mut toolbar = CommandChromeToolbar::new()
        .action(
            CommandChromeAction::new("primary", "Primary")
                .dropdown(dropdown(CommandChromeDropdownTrigger::Primary, false)),
        )
        .action(
            CommandChromeAction::new("split", "Split").dropdown(dropdown(
                CommandChromeDropdownTrigger::SplitSecondary,
                false,
            )),
        );

    assert!(toolbar.open_primary_dropdown(&"split".into()).is_none());
    assert!(
        toolbar
            .open_split_secondary_dropdown(&"primary".into())
            .is_none()
    );

    assert!(toolbar.open_primary_dropdown(&"primary".into()).is_none());
    toolbar.update_dropdown_layout("primary".into(), layout(11));
    toolbar.update_dropdown_layout("split".into(), layout(21));

    let split_events = toolbar.open_split_secondary_dropdown(&"split".into());
    assert!(split_events.is_some());
    let before = toolbar.open_dropdown.as_ref().map(|it| it.placement());
    toolbar.update_dropdown_layout("split".into(), layout(31));
    let after = toolbar.open_dropdown.as_ref().map(|it| it.placement());
    assert!(before.is_some());
    assert!(after.is_some());
    assert_ne!(before, after);

    assert_eq!(
        1,
        toolbar
            .apply_dropdown_key(CommandChromeDropdownKey::ArrowUp)
            .len()
    );
}

#[test]
fn dropdown_open_fail_closed_when_layout_or_trigger_mismatch() {
    let mut toolbar = CommandChromeToolbar::new().action(
        CommandChromeAction::new("action", "Action").dropdown(
            CommandChromeDropdown::new(CommandChromeDropdownTrigger::SplitSecondary)
                .item(CommandChromeDropdownItem::new("item", "Item")),
        ),
    );

    assert!(toolbar.open_primary_dropdown(&"action".into()).is_none());

    toolbar.update_dropdown_layout("action".into(), layout(9));
    assert!(toolbar.open_primary_dropdown(&"action".into()).is_none());
    assert!(
        toolbar
            .open_split_secondary_dropdown(&"action".into())
            .is_some()
    );
}
