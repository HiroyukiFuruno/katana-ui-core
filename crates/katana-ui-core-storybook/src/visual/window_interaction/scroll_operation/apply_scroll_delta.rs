use super::{
    MAX_SCROLL_Y, PanelScrollRegion, StorybookWindowState, apply_text_area_scroll, component_at,
    input_live, panel_scroll_state, panel_scrollbars, scroll_hit, scroll_limits,
};

pub(in super::super) fn apply_scroll_delta(state: &mut StorybookWindowState, delta_y: f32) -> bool {
    apply_scroll_delta_at_root(state, delta_y)
}

pub(in super::super) fn apply_scroll_delta_at(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
    delta_y: f32,
) -> bool {
    if delta_y == 0.0 {
        return false;
    }
    if scroll_hit::preset_tab_at(state, x, y) {
        return state.scroll_preset_tabs(delta_y);
    }
    let region =
        panel_scroll_state::PanelScrollRegionModel::region_at(x, y + state.panel_scroll.root_y);
    let mut changed = scroll_limits::clamp_vertical_offset(state, region);
    if scroll_hit::text_area_at(state, region, x, y) {
        return apply_text_area_scroll(state, delta_y) || changed;
    }
    if let Some(changed) = apply_direct_scroll_target(state, x, y, delta_y) {
        return changed;
    }
    if apply_specialized_component_scroll(state, x, y) {
        return true;
    }
    if let Some(panel) = scroll_hit::panel_child_at(state, region, x, y) {
        return state.screen_state.scroll_panel_vertical(panel, delta_y) || changed;
    }
    if !panel_scrollbars::vertical_region_scrollable_for(
        region,
        state.selected_page,
        state.tree_expansion,
    ) {
        return changed;
    }
    changed |= state.panel_scroll.scroll_delta_with_max(
        region,
        scroll_limits::max_scroll_y(state, region),
        delta_y,
    );
    if region == PanelScrollRegion::Root {
        state.scroll_y = state.panel_scroll.root_y;
    }
    changed
}

pub(super) fn apply_direct_scroll_target(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
    delta_y: f32,
) -> Option<bool> {
    if scroll_hit::list_at(state, x, y) {
        state.screen_state.register_list_scroll();
        return Some(true);
    }
    if scroll_hit::select_box_at(state, x, y) {
        state.screen_state.register_selection_action(
            crate::visual::selection_screen_state::SelectionScreenAction::SelectScroll,
        );
        return Some(true);
    }
    if scroll_hit::scroll_area_at(state, x, y) {
        state.screen_state.register_scroll_area_action(
            crate::visual::window_interaction::scroll_area_operation::ScrollAreaStoryAction::Scroll,
        );
        let _ = state.panel_scroll.scroll_delta_with_max(
            PanelScrollRegion::Preview,
            scroll_limits::max_scroll_y(state, PanelScrollRegion::Preview),
            delta_y,
        );
        return Some(true);
    }
    scroll_hit::tree_view_at(state, x, y).then(|| state.screen_state.scroll_tree_view(delta_y))
}

pub(super) fn apply_specialized_component_scroll(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    let page = state.selected_page;
    if !component_at(state, page, x, y) {
        return false;
    }
    match page {
        "code-diff" => state.screen_state.register_code_diff_scroll_sync(),
        "selection-list" => state.screen_state.register_selection_action(crate::visual::selection_screen_state::SelectionScreenAction::SelectionListScroll),
        "side-menu" => state.screen_state.register_side_menu_action(crate::visual::screen_state_side_menu::SideMenuScreenAction::Scroll),
        "shortcut-cheatsheet" => state.screen_state.register_shortcut_cheatsheet_scroll(),
        "settings-list" => state.screen_state.register_settings_list_action(crate::visual::window_interaction::settings_list_operation::SettingsListStoryAction::Scroll),
        "diagnostics-list" => state.screen_state.register_diagnostics_list_action(crate::visual::window_interaction::diagnostics_list_operation::DiagnosticsListStoryAction::ScrollRetention),
        "virtualization" => state.screen_state.register_virtualization_action(crate::visual::window_interaction::virtualization_state::VirtualizationStoryAction::Scroll),
        _ => return false,
    }
    true
}

pub(in super::super) fn apply_scroll_delta_x_at(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
    delta_x: f32,
) -> bool {
    if delta_x == 0.0 {
        return false;
    }
    if scroll_hit::preset_tab_at(state, x, y) {
        return state.scroll_preset_tabs(delta_x);
    }
    if scroll_hit::tab_strip_at(state, x, y) {
        state.screen_state.register_tabs_horizontal_scroll(delta_x);
        return true;
    }
    let region =
        panel_scroll_state::PanelScrollRegionModel::region_at(x, y + state.panel_scroll.root_y);
    let changed = scroll_limits::clamp_horizontal_offset(state, region);
    if scroll_hit::text_area_at(state, region, x, y) {
        let instance = super::super::component_instance_id_for_page(
            state.selected_page,
            state.selected_instance_id,
        );
        let enabled = input_live::text_area_horizontal_scroll_enabled_for_instance(
            state.preset_index,
            &state.screen_state,
            instance,
        );
        let max_x = input_live::text_area_horizontal_scroll_max_offset_for_instance(
            state.preset_index,
            &state.screen_state,
            instance,
        );
        return state
            .screen_state
            .scroll_text_area_horizontal_for(instance, delta_x, enabled, max_x)
            || changed;
    }
    if let Some(panel) = scroll_hit::panel_child_at(state, region, x, y) {
        return state.screen_state.scroll_panel_horizontal(panel, delta_x) || changed;
    }
    changed
}

pub(super) fn apply_scroll_delta_at_root(state: &mut StorybookWindowState, delta_y: f32) -> bool {
    let changed =
        state
            .panel_scroll
            .scroll_delta_with_max(PanelScrollRegion::Root, MAX_SCROLL_Y, delta_y);
    state.scroll_y = state.panel_scroll.root_y.min(MAX_SCROLL_Y);
    changed
}
