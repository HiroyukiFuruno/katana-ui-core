use super::{
    CollapsiblePanelStoryAction, DISABLED_PRESET_INDEX, LayoutRect, StorybookWindowState,
    dedicated_closeable_tab_strip, dedicated_menu_button, preview_detail, tabs_context_target,
    tabs_group_context_target,
};

pub(in super::super) fn apply_context_click(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if apply_tab_context_click(state, x, y) {
        return true;
    }
    apply_non_tab_context_click(state, x, y)
}

pub(super) fn apply_tab_context_click(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page == "tabs"
        && let Some((group_id, rect)) = tabs_group_context_target(state, x, y)
    {
        let component = preview_detail::component_action_hit_rect("tabs");
        state.screen_state.register_tabs_group_context_menu(
            group_id.as_str(),
            rect.x.saturating_sub(component.x),
            rect.bottom().saturating_sub(component.y),
        );
        return true;
    }
    if state.selected_page == "tabs"
        && let Some((tab_id, rect)) = tabs_context_target(state, x, y)
    {
        state.screen_state.register_tabs_context_menu(
            tab_id.as_str(),
            rect.x
                .saturating_sub(preview_detail::component_action_hit_rect("tabs").x),
            rect.bottom()
                .saturating_sub(preview_detail::component_action_hit_rect("tabs").y),
        );
        return true;
    }
    if state.selected_page == "closeable-tab-strip"
        && let Some((group_id, rect)) = closeable_tab_strip_group_context_target(state, x, y)
    {
        let component = preview_detail::component_action_hit_rect("closeable-tab-strip");
        state.screen_state.register_tabs_group_context_menu(
            group_id.as_str(),
            rect.x.saturating_sub(component.x),
            rect.bottom().saturating_sub(component.y),
        );
        return true;
    }
    if state.selected_page == "closeable-tab-strip"
        && let Some((tab_id, rect)) = closeable_tab_strip_context_target(state, x, y)
    {
        let component = preview_detail::component_action_hit_rect("closeable-tab-strip");
        state.screen_state.register_tabs_context_menu(
            tab_id.as_str(),
            rect.x.saturating_sub(component.x),
            rect.bottom().saturating_sub(component.y),
        );
        return true;
    }
    false
}

pub(super) fn apply_non_tab_context_click(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page == "context-menu" {
        let component = preview_detail::component_action_hit_rect("context-menu");
        if component.contains(x, y) {
            state.screen_state.register_context_menu("context-menu");
            return true;
        }
        if context_menu_is_open(state) {
            state.screen_state.register_context_menu_outside_dismiss();
            return true;
        }
    }
    if state.selected_page == "tree-view"
        && preview_detail::component_action_hit_rect("tree-view").contains(x, y)
    {
        state.screen_state.register_context_menu("tree-view");
        return true;
    }
    if state.selected_page == "menu" && state.screen_state.selection.select_open {
        let component = preview_detail::component_action_hit_rect("menu");
        if !component.contains(x, y) {
            state.screen_state.register_menu_context_dismiss();
            return true;
        }
    }
    if state.selected_page == "menu-button" {
        let component = preview_detail::component_action_hit_rect("menu-button");
        if dedicated_menu_button::trigger_rect(component).contains(x, y) {
            state
                .screen_state
                .register_menu_button_context_open(state.preset_index == DISABLED_PRESET_INDEX);
            return true;
        }
    }
    if state.selected_page == "modal-overlay"
        && preview_detail::component_action_hit_rect("modal-overlay").contains(x, y)
    {
        state.screen_state.register_modal_overlay_context_block();
        return true;
    }
    if state.selected_page == "collapsible-panel"
        && preview_detail::component_action_hit_rect("collapsible-panel").contains(x, y)
    {
        state
            .screen_state
            .register_collapsible_panel_action(CollapsiblePanelStoryAction::ContextPinToggle);
        return true;
    }
    false
}

pub(super) fn context_menu_is_open(state: &StorybookWindowState) -> bool {
    matches!(
        state.screen_state.state_label,
        "context_menu=open" | "context_menu.submenu=[2]"
    )
}

pub(super) fn closeable_tab_strip_group_context_target(
    state: &StorybookWindowState,
    x: usize,
    y: usize,
) -> Option<(String, LayoutRect)> {
    let component = preview_detail::component_action_hit_rect("closeable-tab-strip");
    if !component.contains(x, y) {
        return None;
    }
    dedicated_closeable_tab_strip::group_hit_at(
        component.x,
        component.y,
        x,
        y,
        &state.screen_state.tabs,
    )
}

pub(super) fn closeable_tab_strip_context_target(
    state: &StorybookWindowState,
    x: usize,
    y: usize,
) -> Option<(String, LayoutRect)> {
    let component = preview_detail::component_action_hit_rect("closeable-tab-strip");
    if !component.contains(x, y) {
        return None;
    }
    dedicated_closeable_tab_strip::tab_hit_at(
        component.x,
        component.y,
        x,
        y,
        &state.screen_state.tabs,
    )
}
