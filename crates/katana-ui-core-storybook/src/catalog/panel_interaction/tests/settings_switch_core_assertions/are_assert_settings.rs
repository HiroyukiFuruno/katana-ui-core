use super::*;

pub(in super::super) fn assert_command_palette_settings_are_switchable(
    settings: &[SettingsMutationReport],
) {
    for option in [
        "command_palette.query",
        "command_palette.highlight",
        "command_palette.row_count",
        "command_palette.provider_group",
        "command_palette.shortcut_display",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "command-palette"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "command_palette_settings_changed"
            }),
            "missing command-palette setting mutation for {option}"
        );
    }
}

pub(in super::super) fn assert_startup_state_settings_are_switchable(
    settings: &[SettingsMutationReport],
) {
    for option in [
        "startup_state.state",
        "startup_state.progress",
        "startup_state.label",
        "startup_state.retry",
        "startup_state.cancel",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "startup-state-panel"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "startup_state_settings_changed"
            }),
            "missing startup-state-panel setting mutation for {option}"
        );
    }
}

pub(in super::super) fn assert_settings_list_settings_are_switchable(
    settings: &[SettingsMutationReport],
) {
    for (option, action, event) in [
        (
            "settings_list.label",
            "set_settings_list.label",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.density",
            "set_settings_list.density",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.dirty_visualization",
            "set_settings_list.dirty_visualization",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.query",
            "settings_query_filter",
            "settings_list_query_changed",
        ),
        (
            "settings_list.sections",
            "settings_toggle_section",
            "settings_list_section_collapsed",
        ),
        (
            "settings_list.section_label",
            "set_settings_list.section_label",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.section_description",
            "set_settings_list.section_description",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.section_icon",
            "set_settings_list.section_icon",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.field_count",
            "set_settings_list.field_count",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.section_footer",
            "set_settings_list.section_footer",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.section_collapsible",
            "set_settings_list.section_collapsible",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.default_collapsed",
            "set_settings_list.default_collapsed",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.field_label",
            "set_settings_list.field_label",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.field_description",
            "set_settings_list.field_description",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.control_kind",
            "settings_update_field",
            "settings_list_field_changed",
        ),
        (
            "settings_list.control_options",
            "set_settings_list.control_options",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.custom_control",
            "set_settings_list.custom_control",
            "settings_list_settings_changed",
        ),
        (
            "settings_list.set_value",
            "settings_update_field",
            "settings_list_field_changed",
        ),
        (
            "settings_list.reset",
            "settings_reset_field",
            "settings_list_field_reset",
        ),
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "settings-list"
                    && it.option.name == option
                    && it.action == action
                    && it.event == event
            }),
            "missing settings-list setting mutation for {option}"
        );
    }
}
