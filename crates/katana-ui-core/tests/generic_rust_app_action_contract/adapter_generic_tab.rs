use super::*;

#[test]
fn generic_adapter_dispatch_targets_stable_state_id_after_redraw() {
    let initial = Input::new("Search")
        .stable_state_id("generic.search.input")
        .value("src");
    let action = UiAction::input_value(initial.state_id().clone(), "query");
    let mut rebuilt = Input::new("Search")
        .stable_state_id("generic.search.input")
        .value("src");
    let mut other = Input::new("Other")
        .stable_state_id("generic.other.input")
        .value("untouched");

    let accepted = AdapterActionBridge::dispatch(&mut rebuilt, &action);
    let ignored = AdapterActionBridge::dispatch(&mut other, &action);

    assert!(accepted.handled);
    assert!(!ignored.handled);
    assert_eq!("query", rebuilt.state_snapshot().interaction.value);
    assert_eq!("untouched", other.state_snapshot().interaction.value);
}

#[test]
fn generic_adapter_dispatches_closeable_tab_add_and_group_actions() {
    let mut tabs = CloseableTabStrip::new("workspace")
        .stable_state_id("generic.tabs.group")
        .group(CloseableTabGroup::new("docs", "Docs"))
        .group(CloseableTabGroup::new("review", "Review"))
        .tab(CloseableTab::new("editor", "Editor").group_id("docs"))
        .tab(CloseableTab::new("preview", "Preview").group_id("review"));
    let target = tabs.state().state_id.clone();

    let added = AdapterActionBridge::dispatch(
        &mut tabs,
        &UiAction::tab_add(target.clone(), "logs", "Logs", true),
    );
    let grouped = AdapterActionBridge::dispatch(
        &mut tabs,
        &UiAction::tab_move_to_new_group(target.clone(), "logs", "notes", "Notes"),
    );
    let collapsed = AdapterActionBridge::dispatch(
        &mut tabs,
        &UiAction::tab_toggle_group_collapse(target.clone(), "notes"),
    );
    let renamed = AdapterActionBridge::dispatch(
        &mut tabs,
        &UiAction::tab_rename_group(target.clone(), "notes", "Reference"),
    );
    let recolored = AdapterActionBridge::dispatch(
        &mut tabs,
        &UiAction::tab_set_group_color(target.clone(), "notes", "#5aa65a"),
    );
    let moved_group = AdapterActionBridge::dispatch(
        &mut tabs,
        &UiAction::tab_move_group(target.clone(), "notes", 0),
    );
    let ungrouped =
        AdapterActionBridge::dispatch(&mut tabs, &UiAction::tab_ungroup(target, "notes"));

    assert!(added.handled);
    assert_eq!("logs", added.after.value);
    assert_eq!("tab_add", added.callback_log[0].action);
    assert!(grouped.handled);
    assert_eq!("tab_move_to_new_group", grouped.callback_log[0].action);
    assert!(collapsed.handled);
    assert_eq!(
        "tab_toggle_group_collapse",
        collapsed.callback_log[0].action
    );
    assert!(renamed.handled);
    assert_eq!("tab_rename_group", renamed.callback_log[0].action);
    assert!(recolored.handled);
    assert_eq!("tab_set_group_color", recolored.callback_log[0].action);
    assert!(moved_group.handled);
    assert_eq!("tab_move_group", moved_group.callback_log[0].action);
    assert!(ungrouped.handled);
    assert_eq!("tab_ungroup", ungrouped.callback_log[0].action);
    assert!(
        tabs.options()
            .groups
            .iter()
            .all(|group| group.id.as_str() != "notes")
    );
}

#[test]
fn tab_action_builders_cover_restore_ungrouped_and_close_group_contracts() {
    let target = UiStateId::new("tabs");

    assert!(matches!(
        UiAction::tab_restore_closed(target.clone()),
        UiAction::TabRestoreClosed { target: actual } if actual == target
    ));
    assert!(matches!(
        UiAction::tab_move_to_ungrouped(target.clone(), "preview"),
        UiAction::TabMoveToGroup {
            target: actual,
            tab_id,
            group_id: None
        } if actual == target && tab_id == "preview"
    ));
    assert!(matches!(
        UiAction::tab_close_group(target.clone(), "docs"),
        UiAction::TabCloseGroup {
            target: actual,
            group_id
        } if actual == target && group_id == "docs"
    ));
}

#[test]
fn generic_adapter_dispatches_closeable_tab_typed_event_log() {
    let mut tabs = CloseableTabStrip::new("workspace")
        .stable_state_id("generic.tabs.events")
        .group(CloseableTabGroup::new("docs", "Docs"))
        .tab(CloseableTab::new("editor", "Editor").group_id("docs"));
    let target = tabs.state().state_id.clone();

    let added = AdapterActionBridge::dispatch(
        &mut tabs,
        &UiAction::tab_add(target.clone(), "logs", "Logs", true),
    );
    let grouped = AdapterActionBridge::dispatch(
        &mut tabs,
        &UiAction::tab_move_to_new_group(target.clone(), "logs", "notes", "Notes"),
    );
    let collapsed = AdapterActionBridge::dispatch(
        &mut tabs,
        &UiAction::tab_toggle_group_collapse(target, "notes"),
    );
    let event_names: Vec<&str> = tabs
        .event_log()
        .iter()
        .map(CloseableTabStripEvent::name)
        .collect();

    assert_eq!(
        vec![
            "closeable_tab_added",
            "closeable_tab_group_created",
            "closeable_tab_group_changed",
            "closeable_tab_group_collapse_changed",
        ],
        event_names
    );
    assert!(added.handled);
    assert!(grouped.handled);
    assert!(collapsed.handled);
}
