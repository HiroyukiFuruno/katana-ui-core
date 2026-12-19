use super::*;

pub(in super::super) fn assert_toast_stack_settings_are_switchable(
    settings: &[SettingsMutationReport],
) {
    for option in [
        "toast_stack.position",
        "toast_stack.max_visible",
        "toast_stack.dedup",
        "toast_stack.duration",
        "toast_stack.pause_on_hover",
        "toast_stack.stack_gap",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "toast-stack-manager"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "toast_stack_settings_changed"
            }),
            "missing toast stack setting mutation for {option}"
        );
    }
}

pub(in super::super) fn assert_status_bar_settings_are_switchable(
    settings: &[SettingsMutationReport],
) {
    for option in [
        "status_bar.mode",
        "status_bar.segments",
        "status_bar.density",
        "status_bar.message",
        "status_bar.severity",
        "status_bar.dismiss",
        "status_bar.segment_a11y",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "status-bar"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "status_bar_settings_changed"
            }),
            "missing status bar setting mutation for {option}"
        );
    }
}

pub(in super::super) fn assert_shortcut_combo_settings_are_switchable(
    settings: &[SettingsMutationReport],
) {
    for option in [
        "shortcut_combo.platform_display",
        "shortcut_combo.separator",
        "shortcut_combo.size",
        "shortcut_combo.tone",
        "shortcut_combo.a11y_label",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "shortcut-combo"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "shortcut_combo_settings_changed"
            }),
            "missing shortcut combo setting mutation for {option}"
        );
    }
}

pub(in super::super) fn assert_shortcut_cheatsheet_settings_are_switchable(
    settings: &[SettingsMutationReport],
) {
    for option in [
        "shortcut_cheatsheet.label",
        "shortcut_cheatsheet.groups",
        "shortcut_cheatsheet.group_title",
        "shortcut_cheatsheet.items",
        "shortcut_cheatsheet.item_combo",
        "shortcut_cheatsheet.group_layout",
        "shortcut_cheatsheet.query",
        "shortcut_cheatsheet.selected",
        "shortcut_cheatsheet.result_count",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "shortcut-cheatsheet"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "shortcut_cheatsheet_settings_changed"
            }),
            "missing shortcut cheatsheet setting mutation for {option}"
        );
    }
}

pub(in super::super) fn assert_toolbar_settings_are_switchable(
    settings: &[SettingsMutationReport],
) {
    for option in [
        "toolbar.action_count",
        "toolbar.priority",
        "toolbar.overflow_strategy",
        "toolbar.display_mode",
        "toolbar.density",
        "toolbar.action_priority",
        "toolbar.action_accelerator",
        "toolbar.action_split",
        "toolbar.action_group",
        "toolbar.action_tooltip",
        "toolbar.action_a11y",
        "toolbar.action_disabled",
        "toolbar.group_label",
        "toolbar.group_divider",
        "toolbar.split_disabled",
        "toolbar.split_tooltip",
        "toolbar.split_a11y",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "toolbar"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "toolbar_settings_changed"
            }),
            "missing toolbar setting mutation for {option}"
        );
    }
}

pub(in super::super) fn assert_overlay_settings_are_switchable(
    settings: &[SettingsMutationReport],
) {
    for option in [
        "popover.placement",
        "popover.arrow",
        "popover.focus_management",
        "popover.slot",
        "hover_card.delay",
        "hover_card.placement",
        "hover_card.arrow",
        "hover_card.focus",
        "hover_card.slot",
    ] {
        assert!(
            settings.iter().any(|it| {
                (it.page == "popover" || it.page == "hover-card")
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event.ends_with("_settings_changed")
            }),
            "missing overlay setting mutation for {option}"
        );
    }
}
