use super::{
    DynamicArrayEditorAction, SearchControlScreenAction, SegmentedToggleScreenAction,
    SelectionScreenAction, SettingsListStoryAction, SideMenuScreenAction, SplitPaneStoryAction,
    StorybookWindowState, ThemeTokensStoryAction, dedicated_status_bar, preview_detail,
};

pub(super) fn focus_dynamic_array_editor(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if !preview_detail::component_action_hit_rect("dynamic-array-editor").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_dynamic_array_editor_action(DynamicArrayEditorAction::Focus);
    true
}

pub(super) fn focus_status_bar(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    let origin = preview_detail::component_action_hit_rect("status-bar");
    let Some(index) = dedicated_status_bar::segment_index_at(origin.x, origin.y, x, y) else {
        return false;
    };
    state.screen_state.register_status_bar_segment_focus(index);
    true
}

pub(super) fn focus_side_menu(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if !preview_detail::component_action_hit_rect("side-menu").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_side_menu_action(SideMenuScreenAction::Focus);
    true
}

pub(super) fn focus_selection_list(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if !preview_detail::component_action_hit_rect("selection-list").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_selection_action(SelectionScreenAction::SelectionListFocus);
    true
}

pub(super) fn focus_settings_list(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if !preview_detail::component_action_hit_rect("settings-list").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_settings_list_action(SettingsListStoryAction::FocusField);
    true
}

#[cfg(test)]
#[path = "structured_operation_focus_secondary/tests.rs"]
mod tests;

#[path = "structured_operation_focus_secondary/focus_box_search.rs"]
mod focus_box_search;
pub(super) use focus_box_search::{
    ComponentFocus, focus_hover_card, focus_notification_toast, focus_popover, focus_search_box,
    focus_search_control, focus_split_pane, focus_theme_tokens,
};
