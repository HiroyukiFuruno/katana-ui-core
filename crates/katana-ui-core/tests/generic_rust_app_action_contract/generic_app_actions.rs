use super::*;

#[test]
fn generic_app_action_suite_reuses_public_props_support() {
    let search = katana_ui_core::render_model::UiNode::from(support::search_input());
    let notes = katana_ui_core::render_model::UiNode::from(support::notes_text_area());
    let tabs = katana_ui_core::render_model::UiNode::from(support::generic_tabs());

    support::assert_search_input_contract(&search);
    support::assert_text_area_contract(&notes);
    support::assert_workspace_tab_contract(&tabs);
}

#[test]
fn generic_app_input_icon_button_invokes_callback_without_mutating_text() {
    let mut input = support::search_input();
    let action = UiAction::invoke_callback(input.state_id().clone(), "generic.search.clear");

    let result = input.apply_action(&action);

    assert!(result.handled);
    assert_eq!("generic.search.clear", result.callback_log[0].action);
    assert_eq!("src", result.before.value);
    assert_eq!("src", result.after.value);
}

#[test]
fn generic_app_disabled_input_blocks_icon_button_callback() {
    let mut input = Input::new("Search").disabled(true);
    let action = UiAction::invoke_callback(input.state_id().clone(), "generic.search.clear");

    let result = input.apply_action(&action);

    assert!(!result.handled);
    assert!(result.callback_log.is_empty());
}

#[test]
fn generic_adapter_dispatches_closeable_tab_typed_actions() {
    let mut tabs = support::generic_tabs().stable_state_id("generic.tabs");
    let target = tabs.state().state_id.clone();

    let selected =
        AdapterActionBridge::dispatch(&mut tabs, &UiAction::tab_select(target.clone(), "preview"));
    let pinned = AdapterActionBridge::dispatch(
        &mut tabs,
        &UiAction::tab_pin(target.clone(), "editor", true),
    );
    let moved =
        AdapterActionBridge::dispatch(&mut tabs, &UiAction::tab_move(target.clone(), "editor", 0));
    let grouped = AdapterActionBridge::dispatch(
        &mut tabs,
        &UiAction::tab_move_to_group(target.clone(), "preview", "docs"),
    );
    let closed =
        AdapterActionBridge::dispatch(&mut tabs, &UiAction::tab_close(target.clone(), "preview"));

    assert!(selected.handled);
    assert_eq!("preview", selected.after.value);
    assert_eq!("tab_select", selected.callback_log[0].action);
    assert!(pinned.handled);
    assert_eq!("tab_pin", pinned.callback_log[0].action);
    assert!(moved.handled);
    assert_eq!("tab_move", moved.callback_log[0].action);
    assert!(grouped.handled);
    assert_eq!("tab_move_to_group", grouped.callback_log[0].action);
    assert!(closed.handled);
    assert_eq!("tab_close", closed.callback_log[0].action);
}

#[test]
fn generic_adapter_dispatches_closeable_tab_context_bulk_actions() {
    let mut right = support::generic_tabs().stable_state_id("generic.tabs.bulk.right");
    let right_target = right.state().state_id.clone();
    let closed_right = AdapterActionBridge::dispatch(
        &mut right,
        &UiAction::tab_close_to_right(right_target, "editor"),
    );
    let mut others = support::generic_tabs().stable_state_id("generic.tabs.bulk.others");
    let others_target = others.state().state_id.clone();
    let closed_others = AdapterActionBridge::dispatch(
        &mut others,
        &UiAction::tab_close_others(others_target, "editor"),
    );
    let mut left = support::generic_tabs().stable_state_id("generic.tabs.bulk.left");
    let left_target = left.state().state_id.clone();
    let closed_left = AdapterActionBridge::dispatch(
        &mut left,
        &UiAction::tab_close_to_left(left_target, "preview"),
    );
    let mut all = support::generic_tabs().stable_state_id("generic.tabs.bulk.all");
    let all_target = all.state().state_id.clone();
    let closed_all = AdapterActionBridge::dispatch(&mut all, &UiAction::tab_close_all(all_target));

    assert!(closed_right.handled);
    assert_eq!(2, closed_right.after.item_count);
    assert_eq!("tab_close_to_right", closed_right.callback_log[0].action);
    assert!(closed_others.handled);
    assert_eq!(2, closed_others.after.item_count);
    assert_eq!("tab_close_others", closed_others.callback_log[0].action);
    assert!(closed_left.handled);
    assert_eq!(2, closed_left.after.item_count);
    assert_eq!("tab_close_to_left", closed_left.callback_log[0].action);
    assert!(closed_all.handled);
    assert_eq!(1, closed_all.after.item_count);
    assert_eq!("tab_close_all", closed_all.callback_log[0].action);
}

#[test]
fn generic_adapter_dispatches_closeable_tab_visual_index_selection() {
    let mut tabs = support::generic_tabs().stable_state_id("generic.tabs");
    let target = tabs.state().state_id.clone();

    let result = AdapterActionBridge::dispatch(&mut tabs, &UiAction::set_selected_index(target, 2));

    assert!(result.handled);
    assert_eq!("preview", result.after.value);
    assert_eq!("set_selected_index", result.callback_log[0].action);
}

#[test]
fn generic_app_tabs_support_bulk_context_actions_from_public_api() {
    let mut tabs = support::generic_tabs();

    let closed_right = tabs.apply_action(CloseableTabStripAction::CloseToRight {
        tab_id: CloseableTabId::new("editor"),
    });
    tabs.apply_action(CloseableTabStripAction::AddTab {
        tab: CloseableTab::new("logs", "Logs"),
        activate: true,
    });
    let closed_left = tabs.apply_action(CloseableTabStripAction::CloseToLeft {
        tab_id: CloseableTabId::new("logs"),
    });
    tabs.apply_action(CloseableTabStripAction::AddTab {
        tab: CloseableTab::new("preview", "Preview"),
        activate: true,
    });
    let closed_others = tabs.apply_action(CloseableTabStripAction::CloseOthers {
        tab_id: CloseableTabId::new("preview"),
    });
    let closed_all = tabs.apply_action(CloseableTabStripAction::CloseAll);

    assert_eq!(
        vec![CloseableTabStripEvent::TabClosed {
            tab_id: CloseableTabId::new("preview")
        }],
        closed_right
    );
    assert_eq!(1, closed_left.len());
    assert_eq!(1, closed_others.len());
    assert_eq!(1, closed_all.len());
    assert_eq!(
        Some(&CloseableTabId::new("home")),
        tabs.state().active_tab_id.as_ref()
    );
}
