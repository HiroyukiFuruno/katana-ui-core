use super::super::{StorybookInteractionSpec, spec};

pub(super) fn for_page(page: &str) -> Option<StorybookInteractionSpec> {
    shortcut_spec(page)
        .or_else(|| collection_spec(page))
        .or_else(|| navigation_spec(page))
}

fn shortcut_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "shortcut-combo" => Some(spec(
            "shortcut_platform_preview",
            "shortcut_display_changed",
            "shortcut.platform",
            "MacOS",
            "combo=Command+K",
        )),
        "shortcut-cheatsheet" => Some(spec(
            "shortcut_filter_select",
            "shortcut_selected",
            "shortcut.query",
            "format",
            "selected=format",
        )),
        "settings-list" => Some(spec(
            "settings_filter_update_collapse",
            "settings_field_changed",
            "settings.query",
            "font",
            "dirty=font-size",
        )),
        "attachment-chip" => Some(spec(
            "attachment_status",
            "attachment_status_changed",
            "attachment.status",
            "Error",
            "status=error",
        )),
        "chip-group" => Some(spec(
            "chip_group_overflow",
            "chip_group_overflow_opened",
            "chip_group.overflow",
            "Menu",
            "overflow=open",
        )),
        _ => None,
    }
}

fn collection_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "diagnostics-list" => Some(spec(
            "diagnostic_fix_preview",
            "diagnostic_fix_preview_toggled",
            "diagnostics.group_by",
            "Severity",
            "preview=true",
        )),
        "empty-state" => Some(spec(
            "empty_state_primary",
            "empty_state_actioned",
            "empty_state.primary_action",
            "reload",
            "action=reload",
        )),
        "tree-view" => Some(spec(
            "tree_click_toggle",
            "tree_toggled",
            "interaction.open",
            "false",
            "open=false",
        )),
        "drag-and-drop" => Some(spec(
            "drag_over",
            "drag_over",
            "drop_indicator.kind",
            "after",
            "dragging=true",
        )),
        "closeable-tab-strip" => Some(spec(
            "select_tab",
            "closeable_tab_selected",
            "active_tab_id",
            "settings",
            "tabs.active=settings",
        )),
        _ => None,
    }
}

fn navigation_spec(_page: &str) -> Option<StorybookInteractionSpec> {
    None
}
