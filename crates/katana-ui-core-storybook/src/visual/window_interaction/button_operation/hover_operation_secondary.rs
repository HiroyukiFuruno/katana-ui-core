use super::{
    ColorPickerAction, CommandPaletteStoryAction, DynamicArrayEditorAction,
    SearchControlScreenAction, SegmentedToggleScreenAction, SelectionScreenAction,
    SettingsListStoryAction, SideMenuScreenAction, StorybookWindowState, preview_detail,
    status_bar_operation,
};

pub(super) fn apply(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    hover_data_components(state, x, y)
        || hover_overlay_components(state, x, y)
        || hover_shortcut_components(state, x, y)
        || hover_window_components(state, x, y)
        || hover_selection_components(state, x, y)
        || hover_status_bar(state, x, y)
}

fn hover_data_components(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if !component_hit(state, x, y) {
        return false;
    }
    match state.selected_page {
        "color-picker-rgba" => state
            .screen_state
            .register_color_picker_action(ColorPickerAction::Hover),
        "combo-box" => state
            .screen_state
            .register_selection_action(SelectionScreenAction::ComboHover),
        "command-palette" => state
            .screen_state
            .register_command_palette_action(CommandPaletteStoryAction::Hover),
        "dynamic-array-editor" => state
            .screen_state
            .register_dynamic_array_editor_action(DynamicArrayEditorAction::Hover),
        _ => return false,
    }
    true
}

fn hover_overlay_components(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if state.selected_page == "tooltip" {
        return hover_tooltip(state, x, y);
    }
    if !component_hit(state, x, y) {
        return false;
    }
    match state.selected_page {
        "toast-stack-manager" => state.screen_state.register_toast_stack_hover_pause(),
        "notification-toast" => state.screen_state.register_notification_toast_hover(),
        "popover" => state.screen_state.register_popover_hover(),
        "hover-card" => state.screen_state.register_hover_card_hover(),
        _ => return false,
    }
    true
}

fn hover_tooltip(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    let anchor = crate::visual::dedicated_tooltip::anchor_hit_rect(state.preset_index);
    if anchor.contains(x, y) {
        state.screen_state.register_tooltip_hover_open();
        return true;
    }
    state.screen_state.register_tooltip_hover_close()
}

fn hover_shortcut_components(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if !component_hit(state, x, y) {
        return false;
    }
    match state.selected_page {
        "search-control-strip" => state
            .screen_state
            .register_search_control_action(SearchControlScreenAction::Hover),
        "segmented-toggle" => state
            .screen_state
            .register_segmented_toggle_action(SegmentedToggleScreenAction::Hover),
        "shortcut-combo" => state.screen_state.register_shortcut_combo_hover(),
        "shortcut-cheatsheet" => state.screen_state.register_shortcut_cheatsheet_hover(),
        _ => return false,
    }
    true
}

fn hover_window_components(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if !component_hit(state, x, y) {
        return false;
    }
    match state.selected_page {
        "skeleton-cluster" => state.screen_state.register_skeleton_cluster_hover(),
        "motion" => state.screen_state.register_motion_hover(),
        "window-control-button-group" => state.screen_state.register_window_control_hover(),
        "startup-state-panel" => state.screen_state.register_startup_state_hover(),
        "attachment-chip" => state.screen_state.register_attachment_chip_hover(),
        "chip-group" => state.screen_state.register_chip_group_hover(),
        _ => return false,
    }
    true
}

fn hover_selection_components(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if !component_hit(state, x, y) {
        return false;
    }
    match state.selected_page {
        "side-menu" => state
            .screen_state
            .register_side_menu_action(SideMenuScreenAction::Hover),
        "select-box" => state
            .screen_state
            .register_selection_action(SelectionScreenAction::SelectHover),
        "selection-list" => state
            .screen_state
            .register_selection_action(SelectionScreenAction::SelectionListHover),
        "settings-list" => state
            .screen_state
            .register_settings_list_action(SettingsListStoryAction::HoverField),
        "modal-overlay" => state.screen_state.register_modal_overlay_hover(),
        _ => return false,
    }
    true
}

fn hover_status_bar(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if state.selected_page != "status-bar" {
        return false;
    }
    let Some(index) = status_bar_operation::segment_index_at(state.selected_page, x, y) else {
        return false;
    };
    state.screen_state.register_status_bar_segment_hover(index);
    true
}

fn component_hit(state: &StorybookWindowState, x: usize, y: usize) -> bool {
    preview_detail::component_action_hit_rect(state.selected_page).contains(x, y)
}
