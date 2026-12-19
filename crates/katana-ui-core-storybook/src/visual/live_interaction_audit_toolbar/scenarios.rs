use super::{
    ATTACHMENT_CHIP_PAGE, CHIP_GROUP_PAGE, COLLAPSIBLE_PANEL_PAGE, DIAGNOSTICS_LIST_PAGE,
    DRAG_AND_DROP_PAGE, EMPTY_STATE_PAGE, MOTION_PAGE, PAGE, SETTINGS_LIST_PAGE,
    SHORTCUT_CHEATSHEET_PAGE, SHORTCUT_COMBO_PAGE, SKELETON_CLUSTER_PAGE, STARTUP_STATE_PAGE,
    STATUS_BAR_PAGE, StorybookLiveInteractionScenario, THEME_TOKENS_PAGE, TREE_VIEW_PAGE,
    VIRTUALIZATION_PAGE, WINDOW_CONTROL_PAGE, attachment_chip_focus_scenario,
    attachment_chip_hover_scenario, attachment_chip_keyboard_scenario, chip_group_focus_scenario,
    chip_group_hover_scenario, chip_group_keyboard_scenario, collapsible_panel_context_scenario,
    collapsible_panel_focus_scenario, collapsible_panel_hover_scenario,
    collapsible_panel_keyboard_scenario, diagnostics_list_focus_scenario,
    diagnostics_list_hover_scenario, diagnostics_list_keyboard_scenario,
    diagnostics_list_scroll_scenario, drag_and_drop_drag_scenario, drag_and_drop_focus_scenario,
    drag_and_drop_hover_scenario, drag_and_drop_keyboard_scenario, drag_and_drop_resize_scenario,
    drag_and_drop_scroll_scenario, empty_state_focus_scenario, empty_state_hover_scenario,
    empty_state_keyboard_scenario, live_interaction_audit_toolbar_layout_scenarios,
    motion_focus_scenario, motion_hover_scenario, motion_keyboard_scenario,
    settings_list_focus_scenario, settings_list_hover_scenario, settings_list_keyboard_scenario,
    settings_list_scroll_scenario, shortcut_cheatsheet_focus_scenario,
    shortcut_cheatsheet_hover_scenario, shortcut_cheatsheet_keyboard_scenario,
    shortcut_cheatsheet_scroll_scenario, shortcut_combo_focus_scenario,
    shortcut_combo_hover_scenario, shortcut_combo_keyboard_scenario,
    skeleton_cluster_focus_scenario, skeleton_cluster_hover_scenario,
    skeleton_cluster_keyboard_scenario, startup_state_focus_scenario, startup_state_hover_scenario,
    startup_state_keyboard_scenario, status_bar_focus_scenario, status_bar_hover_scenario,
    status_bar_keyboard_scenario, theme_tokens_focus_scenario, theme_tokens_hover_scenario,
    theme_tokens_keyboard_scenario, theme_tokens_resize_scenario, toolbar_focus_scenario,
    toolbar_hover_scenario, toolbar_keyboard_scenario, tree_view_focus_scenario,
    tree_view_hover_scenario, tree_view_keyboard_scenario, tree_view_scroll_scenario,
    virtualization_focus_scenario, virtualization_keyboard_scenario,
    virtualization_scroll_scenario, window_control_focus_scenario, window_control_hover_scenario,
    window_control_keyboard_scenario,
};

pub(in super::super) fn scenarios(page: &'static str) -> Vec<StorybookLiveInteractionScenario> {
    live_interaction_audit_toolbar_layout_scenarios::scenarios(page)
        .or_else(|| collection_scenarios(page))
        .or_else(|| component_scenarios(page))
        .or_else(|| shortcut_scenarios(page))
        .unwrap_or_default()
}

pub(super) fn collection_scenarios(
    page: &'static str,
) -> Option<Vec<StorybookLiveInteractionScenario>> {
    let scenarios = match page {
        COLLAPSIBLE_PANEL_PAGE => vec![
            collapsible_panel_hover_scenario(),
            collapsible_panel_focus_scenario(),
            collapsible_panel_keyboard_scenario(),
            collapsible_panel_context_scenario(),
        ],
        VIRTUALIZATION_PAGE => vec![
            virtualization_focus_scenario(),
            virtualization_keyboard_scenario(),
            virtualization_scroll_scenario(),
        ],
        DIAGNOSTICS_LIST_PAGE => vec![
            diagnostics_list_hover_scenario(),
            diagnostics_list_focus_scenario(),
            diagnostics_list_keyboard_scenario(),
            diagnostics_list_scroll_scenario(),
        ],
        EMPTY_STATE_PAGE => vec![
            empty_state_hover_scenario(),
            empty_state_focus_scenario(),
            empty_state_keyboard_scenario(),
        ],
        TREE_VIEW_PAGE => vec![
            tree_view_hover_scenario(),
            tree_view_focus_scenario(),
            tree_view_keyboard_scenario(),
            tree_view_scroll_scenario(),
        ],
        DRAG_AND_DROP_PAGE => vec![
            drag_and_drop_hover_scenario(),
            drag_and_drop_focus_scenario(),
            drag_and_drop_keyboard_scenario(),
            drag_and_drop_drag_scenario(),
            drag_and_drop_scroll_scenario(),
            drag_and_drop_resize_scenario(),
        ],
        _ => return None,
    };
    Some(scenarios)
}

pub(super) fn component_scenarios(
    page: &'static str,
) -> Option<Vec<StorybookLiveInteractionScenario>> {
    let scenarios = match page {
        SKELETON_CLUSTER_PAGE => vec![
            skeleton_cluster_hover_scenario(),
            skeleton_cluster_focus_scenario(),
            skeleton_cluster_keyboard_scenario(),
        ],
        MOTION_PAGE => vec![
            motion_hover_scenario(),
            motion_focus_scenario(),
            motion_keyboard_scenario(),
        ],
        WINDOW_CONTROL_PAGE => vec![
            window_control_hover_scenario(),
            window_control_focus_scenario(),
            window_control_keyboard_scenario(),
        ],
        STARTUP_STATE_PAGE => vec![
            startup_state_hover_scenario(),
            startup_state_focus_scenario(),
            startup_state_keyboard_scenario(),
        ],
        ATTACHMENT_CHIP_PAGE => vec![
            attachment_chip_hover_scenario(),
            attachment_chip_focus_scenario(),
            attachment_chip_keyboard_scenario(),
        ],
        CHIP_GROUP_PAGE => vec![
            chip_group_hover_scenario(),
            chip_group_focus_scenario(),
            chip_group_keyboard_scenario(),
        ],
        STATUS_BAR_PAGE => vec![
            status_bar_hover_scenario(),
            status_bar_focus_scenario(),
            status_bar_keyboard_scenario(),
        ],
        THEME_TOKENS_PAGE => vec![
            theme_tokens_hover_scenario(),
            theme_tokens_focus_scenario(),
            theme_tokens_keyboard_scenario(),
            theme_tokens_resize_scenario(),
        ],
        _ => return None,
    };
    Some(scenarios)
}

pub(super) fn shortcut_scenarios(
    page: &'static str,
) -> Option<Vec<StorybookLiveInteractionScenario>> {
    let scenarios = match page {
        SHORTCUT_COMBO_PAGE => vec![
            shortcut_combo_hover_scenario(),
            shortcut_combo_focus_scenario(),
            shortcut_combo_keyboard_scenario(),
        ],
        SHORTCUT_CHEATSHEET_PAGE => vec![
            shortcut_cheatsheet_hover_scenario(),
            shortcut_cheatsheet_focus_scenario(),
            shortcut_cheatsheet_keyboard_scenario(),
            shortcut_cheatsheet_scroll_scenario(),
        ],
        SETTINGS_LIST_PAGE => vec![
            settings_list_hover_scenario(),
            settings_list_focus_scenario(),
            settings_list_keyboard_scenario(),
            settings_list_scroll_scenario(),
        ],
        PAGE => vec![
            toolbar_hover_scenario(),
            toolbar_focus_scenario(),
            toolbar_keyboard_scenario(),
        ],
        _ => return None,
    };
    Some(scenarios)
}
