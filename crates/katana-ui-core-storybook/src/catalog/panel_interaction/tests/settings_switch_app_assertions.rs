use super::*;

pub(super) fn assert_empty_state_settings_are_switchable(settings: &[SettingsMutationReport]) {
    for option in [
        "empty_state.heading",
        "empty_state.body",
        "empty_state.icon",
        "empty_state.illustration",
        "empty_state.tone",
        "empty_state.size",
        "empty_state.alignment",
        "empty_state.actions",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "empty-state"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "empty_state_settings_changed"
            }),
            "missing empty-state setting mutation for {option}"
        );
    }
}

pub(super) fn assert_color_picker_settings_are_switchable(settings: &[SettingsMutationReport]) {
    for option in [
        "color_picker.rgba",
        "color_picker.value",
        "color_picker.open",
        "color_picker.hue",
        "color_picker.alpha",
        "color_picker.blending",
        "color_picker.color_area",
        "color_picker.trigger_size",
        "color_picker.title",
        "color_picker.rgba_mode",
        "color_picker.panel_scale_percent",
        "color_picker.trigger_border",
        "color_picker.eyedropper_callback",
        "color_picker.readonly",
        "color_picker.disabled",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "color-picker-rgba"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "color_picker_settings_changed"
            }),
            "missing color picker setting mutation for {option}"
        );
    }
}

pub(super) fn assert_text_area_settings_are_switchable(settings: &[SettingsMutationReport]) {
    for option in [
        "text_area.submit_key",
        "text_area.newline_key",
        "text_area.tab_behavior",
        "text_area.auto_grow",
        "text_area.wrap_policy",
        "text_area.resize_enabled",
        "text_area.vertical_scroll_enabled",
        "text_area.horizontal_scroll_enabled",
        "text_area.vertical_scrollbar_visible",
        "text_area.horizontal_scrollbar_visible",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "text-area"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "text_area_settings_changed"
            }),
            "missing text-area setting mutation for {option}"
        );
    }
}

#[path = "settings_switch_app_assertions/are_assert_settings.rs"]
mod are_assert_settings;
pub(super) use are_assert_settings::{
    assert_overlay_settings_are_switchable, assert_shortcut_cheatsheet_settings_are_switchable,
    assert_shortcut_combo_settings_are_switchable, assert_status_bar_settings_are_switchable,
    assert_toast_stack_settings_are_switchable, assert_toolbar_settings_are_switchable,
};

#[path = "settings_switch_app_assertions/assert_banner_settings_are.rs"]
mod assert_banner_settings_are;
pub(super) use assert_banner_settings_are::{
    assert_banner_settings_are_switchable, assert_card_settings_are_switchable,
    assert_chip_settings_are_switchable, assert_diagnostics_settings_are_switchable,
};
