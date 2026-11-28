use super::dedicated_closeable_tab_strip;
use super::preview_detail;
use super::window_interaction::{StorybookWindowState, apply_click};

const PAGE: &str = "closeable-tab-strip";

pub(super) fn closeable_state() -> StorybookWindowState {
    StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    }
}

pub(super) fn click_tab_context_command(
    state: &mut StorybookWindowState,
    tab_id: &str,
    command_index: usize,
) -> Result<(), String> {
    open_tab_context_menu(state, tab_id)?;
    click_open_context_command(state, command_index)
}

pub(super) fn open_tab_context_menu(
    state: &mut StorybookWindowState,
    tab_id: &str,
) -> Result<(), String> {
    let component = preview_detail::component_action_hit_rect(PAGE);
    let tab = dedicated_closeable_tab_strip::tab_rect_for_test(&state.screen_state.tabs, tab_id)
        .ok_or_else(|| format!("tab rect is missing for {tab_id}"))?;
    assert!(super::window_interaction::apply_context_click_for_test(
        state,
        component.x + tab.x + 1,
        component.y + tab.y + 1,
    ));
    Ok(())
}

pub(super) fn open_group_context_menu(
    state: &mut StorybookWindowState,
    group_id: &str,
) -> Result<(), String> {
    let component = preview_detail::component_action_hit_rect(PAGE);
    let group =
        dedicated_closeable_tab_strip::group_rect_for_test(&state.screen_state.tabs, group_id)
            .ok_or_else(|| "group rect is missing".to_string())?;
    assert!(super::window_interaction::apply_context_click_for_test(
        state,
        component.x + group.x + 1,
        component.y + group.y + 1,
    ));
    Ok(())
}

pub(super) fn has_tab(state: &StorybookWindowState, tab_id: &str) -> bool {
    state
        .screen_state
        .tabs
        .tabs
        .iter()
        .any(|tab| tab.id == tab_id)
}

pub(super) fn tab_order(state: &StorybookWindowState) -> Vec<&str> {
    state
        .screen_state
        .tabs
        .tabs
        .iter()
        .map(|tab| tab.id.as_str())
        .collect()
}

pub(super) fn active_tab(
    state: &StorybookWindowState,
) -> Result<&super::screen_state_tabs::TabsScreenTab, String> {
    state
        .screen_state
        .tabs
        .active_tab()
        .ok_or_else(|| "active tab is missing".to_string())
}

pub(super) fn click_open_context_command(
    state: &mut StorybookWindowState,
    command_index: usize,
) -> Result<(), String> {
    let component = preview_detail::component_action_hit_rect(PAGE);
    let labels =
        dedicated_closeable_tab_strip::context_menu_labels_for_test(&state.screen_state.tabs);
    let menu = dedicated_closeable_tab_strip::context_menu_rect_for_test(&state.screen_state.tabs)
        .ok_or_else(|| "context menu rect is missing".to_string())?;
    let row_height = menu.height / labels.len();
    assert!(apply_click(
        state,
        component.x + menu.x + 1,
        component.y + menu.y + command_index * row_height + 1,
    ));
    Ok(())
}
