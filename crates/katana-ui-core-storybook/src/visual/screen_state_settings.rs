mod options;

pub(in crate::visual) fn format_setting_action(option: &str) -> &'static str {
    options::format_text_entry_setting(option)
        .or_else(|| options::format_text_area_setting(option))
        .or_else(|| options::format_toolbar_setting(option))
        .or_else(|| options::format_common_setting(option))
        .or_else(|| format_namespaced_setting_action(option))
        .unwrap_or("settings_option_changed")
}

pub(in crate::visual) fn format_setting_event(page: &str) -> &'static str {
    match page {
        "theme-tokens" => "theme_settings_changed",
        "text" => "text_settings_changed",
        "icon" => "icon_settings_changed",
        "button" | "text-button" | "svg-button" | "icon-text-button" => "button_settings_changed",
        "text-input" | "search-box" => "input_settings_changed",
        "text-area" => "text_area_settings_changed",
        "color-swatch" | "color-picker-rgba" => "color_settings_changed",
        "tree-view" => "tree_settings_changed",
        "context-menu" => "context_menu_settings_changed",
        "tabs" => "tabs_settings_changed",
        "toolbar" => "toolbar_settings_changed",
        "badge" | "chip" | "attachment-chip" | "chip-group" => "chip_settings_changed",
        page => grouped_setting_event(page),
    }
}

fn grouped_setting_event(page: &str) -> &'static str {
    match page {
        "divider" | "spacer" | "key-cap" | "loading-dots" | "spinner" | "progress-bar"
        | "skeleton" | "motion" | "slide-control" => "atom_settings_changed",
        "checkbox" | "radio" | "toggle" | "segmented-toggle" | "combo-box" | "select-box"
        | "selection-list" | "menu-button" => "selection_settings_changed",
        "tooltip" | "popover" | "modal" | "modal-overlay" | "hover-card" => {
            "overlay_settings_changed"
        }
        "card"
        | "list"
        | "menu"
        | "form-field"
        | "breadcrumb"
        | "side-menu"
        | "banner"
        | "toast-stack-manager"
        | "notification-toast"
        | "collapsible-panel" => "surface_settings_changed",
        "accordion"
        | "code-diff"
        | "drag-and-drop"
        | "shortcut-combo"
        | "shortcut-cheatsheet"
        | "skeleton-cluster"
        | "window-control-button-group"
        | "startup-state-panel"
        | "closeable-tab-strip" => "runtime_settings_changed",
        "command-palette"
        | "dynamic-array-editor"
        | "settings-list"
        | "status-bar"
        | "empty-state"
        | "diagnostics-list"
        | "search-control-strip" => "molecule_settings_changed",
        "row" | "column" | "stack" | "grid" | "scroll-area" | "split-pane" | "align-center"
        | "panel" | "virtualization" => "layout_settings_changed",
        _ => "component_settings_changed",
    }
}

fn format_namespaced_setting_action(option: &str) -> Option<&'static str> {
    let namespace = option.split_once('.')?.0;
    if let Some(action) = format_collection_namespace(namespace) {
        return Some(action);
    }
    let action = match namespace {
        "a11y" => "settings_a11y_option",
        "action" => "settings_action_option",
        "badge" => "settings_badge_option",
        "banner" => "settings_banner_option",
        "button" => "settings_button_option",
        "card" => "settings_card_option",
        "chip" => "settings_chip_option",
        "code_diff" => "settings_code_diff_option",
        "collapsible_panel" => "settings_collapsible_panel_option",
        "color" => "settings_color_option",
        "color_picker" => "settings_color_picker_option",
        "content" => "settings_content_option",
        "context_menu" => "settings_context_menu_option",
        "drag" => "settings_drag_option",
        "empty_state" => "settings_empty_state_option",
        "form_field" => "settings_form_field_option",
        "hover_card" => "settings_hover_card_option",
        "icon" => "settings_icon_option",
        "interaction" => "settings_interaction_option",
        "loading" => "settings_loading_option",
        "motion" => "settings_motion_option",
        "progress" => "settings_progress_option",
        "shortcut_combo" => "settings_shortcut_combo_option",
        "skeleton" => "settings_skeleton_option",
        "skeleton_cluster" => "settings_skeleton_cluster_option",
        "split_pane" => "settings_split_pane_option",
        "startup_state" => "settings_startup_state_option",
        "status" => "settings_status_option",
        "status_bar" => "settings_status_bar_option",
        "text" => "settings_text_option",
        "text_area" => "settings_text_area_option",
        "text_entry" => "settings_text_entry_option",
        "theme" => "settings_theme_option",
        "virtualization" => "settings_virtualization_option",
        "viewport" => "settings_viewport_option",
        "visual" => "settings_visual_option",
        "window_control" => "settings_window_control_option",
        _ => return None,
    };
    Some(action)
}

fn format_collection_namespace(namespace: &str) -> Option<&'static str> {
    let action = match namespace {
        "accordion" => "settings_accordion_option",
        "array" => "settings_array_option",
        "attachment" => "settings_attachment_option",
        "breadcrumb" => "settings_breadcrumb_option",
        "chip_group" => "settings_chip_group_option",
        "combo" => "settings_combo_option",
        "command_palette" => "settings_command_palette_option",
        "diagnostics" => "settings_diagnostics_option",
        "list" => "settings_list_option",
        "menu" => "settings_menu_option",
        "search_control" => "settings_search_control_option",
        "selection_list" => "settings_selection_list_option",
        "settings_list" => "settings_settings_list_option",
        "select" => "settings_select_option",
        "shortcut_cheatsheet" => "settings_shortcut_cheatsheet_option",
        "side_menu" => "settings_side_menu_option",
        "tabs" => "settings_tabs_option",
        _ => return None,
    };
    Some(action)
}

#[cfg(test)]
mod tests {
    use super::{format_setting_action, format_setting_event};

    #[test]
    fn unknown_page_and_namespace_use_component_fallbacks() {
        assert_eq!(
            "component_settings_changed",
            format_setting_event("unknown")
        );
        assert_eq!(
            "settings_option_changed",
            format_setting_action("unknown.option")
        );
    }
}
