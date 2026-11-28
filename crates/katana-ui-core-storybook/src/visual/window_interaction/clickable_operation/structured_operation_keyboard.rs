use super::{
    CollapsiblePanelStoryAction, CommandPaletteStoryAction, DiagnosticsListStoryAction,
    DragAndDropAction, DynamicArrayEditorAction, LayoutStoryAction, ScrollAreaStoryAction,
    SearchControlScreenAction, SegmentedToggleScreenAction, SelectionScreenAction,
    SettingsListStoryAction, SideMenuScreenAction, SplitPaneStoryAction, StorybookWindowState,
    ThemeTokensStoryAction, VirtualizationStoryAction,
};

pub(in crate::visual::window_interaction::clickable_operation) fn keyboard_activate(
    state: &mut StorybookWindowState,
) -> bool {
    activate_structure_navigation(state)
        || activate_layout_and_surface(state)
        || activate_shortcut_components(state)
        || activate_selection_components(state)
}

fn activate_structure_navigation(state: &mut StorybookWindowState) -> bool {
    match state.selected_page {
        "command-palette" => state
            .screen_state
            .register_command_palette_action(CommandPaletteStoryAction::KeyboardExecute),
        "collapsible-panel" => state
            .screen_state
            .register_collapsible_panel_action(CollapsiblePanelStoryAction::KeyboardToggle),
        "virtualization" => state
            .screen_state
            .register_virtualization_action(VirtualizationStoryAction::KeyboardFocus),
        "diagnostics-list" => state
            .screen_state
            .register_diagnostics_list_action(DiagnosticsListStoryAction::KeyboardNavigate),
        "empty-state" => state.screen_state.register_empty_state_keyboard_action(),
        "tree-view" => state.screen_state.register_tree_view_keyboard_select(),
        "drag-and-drop" => state
            .screen_state
            .register_drag_and_drop_action(DragAndDropAction::KeyboardDrop),
        "panel" => state.screen_state.register_panel_keyboard_scroll(),
        _ => return false,
    }
    true
}

fn activate_layout_and_surface(state: &mut StorybookWindowState) -> bool {
    match state.selected_page {
        "row" => state
            .screen_state
            .register_layout_action(LayoutStoryAction::RowKeyboard),
        "column" => state
            .screen_state
            .register_layout_action(LayoutStoryAction::ColumnKeyboard),
        "stack" => state
            .screen_state
            .register_layout_action(LayoutStoryAction::StackKeyboard),
        "grid" => state
            .screen_state
            .register_layout_action(LayoutStoryAction::GridKeyboard),
        "align-center" => state
            .screen_state
            .register_layout_action(LayoutStoryAction::AlignCenterKeyboard),
        "scroll-area" => state
            .screen_state
            .register_scroll_area_action(ScrollAreaStoryAction::Keyboard),
        "split-pane" => state
            .screen_state
            .register_split_pane_action(SplitPaneStoryAction::Keyboard),
        "theme-tokens" => state
            .screen_state
            .register_theme_tokens_action(ThemeTokensStoryAction::Keyboard),
        "dynamic-array-editor" => state
            .screen_state
            .register_dynamic_array_editor_action(DynamicArrayEditorAction::KeyboardEdit),
        "notification-toast" => state
            .screen_state
            .register_notification_toast_keyboard_dismiss(),
        "popover" => state.screen_state.register_popover_keyboard_escape(),
        "search-box" => state.screen_state.register_search_box_action(
            crate::visual::search_box_screen_state::SearchBoxScreenAction::KeyboardSubmit,
        ),
        _ => return false,
    }
    true
}

fn activate_shortcut_components(state: &mut StorybookWindowState) -> bool {
    match state.selected_page {
        "search-control-strip" => state
            .screen_state
            .register_search_control_action(SearchControlScreenAction::KeyboardNext),
        "segmented-toggle" => state
            .screen_state
            .register_segmented_toggle_action(SegmentedToggleScreenAction::KeyboardSelect),
        "shortcut-combo" => state
            .screen_state
            .register_shortcut_combo_keyboard_preview(),
        "shortcut-cheatsheet" => state
            .screen_state
            .register_shortcut_cheatsheet_keyboard_select(),
        "skeleton-cluster" => state
            .screen_state
            .register_skeleton_cluster_keyboard_reduce_motion(),
        "motion" => state.screen_state.register_motion_keyboard_tick(),
        "window-control-button-group" => state
            .screen_state
            .register_window_control_keyboard_restore(),
        "startup-state-panel" => state.screen_state.register_startup_state_keyboard_retry(),
        "attachment-chip" => state.screen_state.register_attachment_chip_keyboard_retry(),
        "chip-group" => state.screen_state.register_chip_group_keyboard_dismiss(),
        _ => return false,
    }
    true
}

fn activate_selection_components(state: &mut StorybookWindowState) -> bool {
    match state.selected_page {
        "status-bar" => state.screen_state.register_status_bar_keyboard_activate(),
        "side-menu" => state
            .screen_state
            .register_side_menu_action(SideMenuScreenAction::KeyboardNext),
        "select-box" => state
            .screen_state
            .register_selection_action(SelectionScreenAction::SelectKeyboardSelect),
        "selection-list" => state
            .screen_state
            .register_selection_action(SelectionScreenAction::SelectionListKeyboardNext),
        "settings-list" => state
            .screen_state
            .register_settings_list_action(SettingsListStoryAction::KeyboardNext),
        _ => return false,
    }
    true
}
