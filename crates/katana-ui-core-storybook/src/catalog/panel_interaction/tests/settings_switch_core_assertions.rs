use super::*;

pub(super) fn assert_window_control_settings_are_switchable(settings: &[SettingsMutationReport]) {
    for option in [
        "window_control.position",
        "window_control.size",
        "window_control.controls",
        "window_control.visibility",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "window-control-button-group"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "window_control_settings_changed"
            }),
            "missing window-control-button-group setting mutation for {option}"
        );
    }
}

pub(super) fn assert_collapsible_panel_settings_are_switchable(
    settings: &[SettingsMutationReport],
) {
    for option in [
        "collapsible_panel.mode",
        "collapsible_panel.width",
        "collapsible_panel.pinned",
        "collapsible_panel.expand_on_hover",
        "collapsible_panel.resize_handle",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "collapsible-panel"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "collapsible_panel_settings_changed"
            }),
            "missing collapsible-panel setting mutation for {option}"
        );
    }
}

pub(super) fn assert_search_control_strip_settings_are_switchable(
    settings: &[SettingsMutationReport],
) {
    for option in [
        "search_control.query",
        "search_control.match_case",
        "search_control.whole_word",
        "search_control.use_regex",
        "search_control.replace_mode",
        "search_control.result_count",
        "search_control.active_index",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "search-control-strip"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "search_control_strip_settings_changed"
            }),
            "missing search-control-strip setting mutation for {option}"
        );
    }
}

pub(super) fn assert_scroll_area_settings_are_switchable(settings: &[SettingsMutationReport]) {
    for option in [
        "scroll_area.axis",
        "scroll_area.offset",
        "scroll_area.viewport",
        "scroll_area.content",
        "scroll_area.scrollbar_visibility",
        "scroll_area.scrollbar_placement",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "scroll-area"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "scroll_area_settings_changed"
            }),
            "missing scroll-area setting mutation for {option}"
        );
    }
}

pub(super) fn assert_split_pane_settings_are_switchable(settings: &[SettingsMutationReport]) {
    for option in [
        "split_pane.axis",
        "split_pane.gap",
        "split_pane.alignment",
        "split_pane.overflow",
        "split_pane.ratio_percent",
        "split_pane.min_percent",
        "split_pane.max_percent",
        "split_pane.reset_percent",
        "split_pane.handle_width_px",
        "split_pane.resize_mode",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "split-pane"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "split_pane_settings_changed"
            }),
            "missing split-pane setting mutation for {option}"
        );
    }
}

pub(super) fn assert_motion_settings_are_switchable(settings: &[SettingsMutationReport]) {
    for option in [
        "motion.primitive",
        "motion.duration",
        "motion.easing",
        "motion.distance",
        "motion.reduced_policy",
        "motion.disable_context",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "motion"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "motion_settings_changed"
            }),
            "missing motion setting mutation for {option}"
        );
    }
}

#[path = "settings_switch_core_assertions/are_assert_settings.rs"]
mod are_assert_settings;
pub(super) use are_assert_settings::{
    assert_command_palette_settings_are_switchable, assert_settings_list_settings_are_switchable,
    assert_startup_state_settings_are_switchable,
};
