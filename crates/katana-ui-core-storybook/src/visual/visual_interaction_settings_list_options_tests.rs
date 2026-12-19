use super::visual_interaction_test_support::component_body_pixel_diff;

use super::window_interaction::{
    StorybookWindowState, apply_click, apply_clickable_keyboard_activation_for_audit,
    apply_hover_at, apply_settings_list_scroll_for_audit, focus_clickable_at_for_audit,
};

use super::{layout_metrics, preview_detail, render, storybook_ui_option_contract};

const PAGE: &str = "settings-list";

const PRIMARY_INSTANCE: &str = "settings-list.primary";

const SECONDARY_INSTANCE: &str = "settings-list.secondary";

#[test]
fn settings_list_live_hover_focus_keyboard_and_scroll_use_core_actions() {
    let target = preview_detail::component_action_hit_rect(PAGE);
    let mut hover = page_state();
    let before_hover = render_state(&hover);
    assert!(apply_hover_at(&mut hover, target.x + 1, target.y + 1));
    let after_hover = render_state(&hover);
    assert_eq!("settings_hover_field", hover.screen_state.last_action);
    assert_eq!("hover_start", hover.screen_state.last_event);
    assert_eq!("hover=app.font-size", hover.screen_state.state_label);
    assert!(hover.screen_state.live.settings_list.hovered);
    assert!(component_body_pixel_diff(PAGE, &before_hover, &after_hover) > 0);

    let mut keyboard = page_state();
    assert!(focus_clickable_at_for_audit(
        &mut keyboard,
        target.x + 1,
        target.y + 1
    ));
    assert_eq!("settings_focus_field", keyboard.screen_state.last_action);
    assert_eq!("settings_field_focused", keyboard.screen_state.last_event);
    assert_eq!("focus=app.font-size", keyboard.screen_state.state_label);
    let before_key = render_state(&keyboard);
    assert!(apply_clickable_keyboard_activation_for_audit(&mut keyboard));
    let after_key = render_state(&keyboard);
    assert_eq!("settings_keyboard_next", keyboard.screen_state.last_action);
    assert_eq!("settings_field_focused", keyboard.screen_state.last_event);
    assert_eq!("focus=next", keyboard.screen_state.state_label);
    assert!(component_body_pixel_diff(PAGE, &before_key, &after_key) > 0);

    let mut scroll = page_state();
    let before_scroll = render_state(&scroll);
    assert!(apply_settings_list_scroll_for_audit(
        &mut scroll,
        target.x + 1,
        target.y + 1
    ));
    let after_scroll = render_state(&scroll);
    assert_eq!("settings_scroll", scroll.screen_state.last_action);
    assert_eq!("scroll_by", scroll.screen_state.last_event);
    assert_eq!("scroll=1", scroll.screen_state.state_label);
    assert!(component_body_pixel_diff(PAGE, &before_scroll, &after_scroll) > 0);
}

const EXPECTED_STATES: &[(&str, &str)] = &[
    (
        "settings_list.label",
        "settings_list.label=Workspace settings",
    ),
    ("settings_list.density", "settings_list.density=Compact"),
    (
        "settings_list.dirty_visualization",
        "settings_list.dirty=Highlight",
    ),
    ("settings_list.query", "settings_list.query=format"),
    ("settings_list.sections", "settings_list.sections=app+lint"),
    (
        "settings_list.section_label",
        "settings_list.section.label=Editor",
    ),
    (
        "settings_list.section_description",
        "settings_list.section.description=visible",
    ),
    (
        "settings_list.section_icon",
        "settings_list.section.icon=gear",
    ),
    ("settings_list.field_count", "settings_list.field.count=5"),
    (
        "settings_list.section_footer",
        "settings_list.section.footer=policy",
    ),
    (
        "settings_list.section_collapsible",
        "settings_list.section.collapsible=true",
    ),
    (
        "settings_list.default_collapsed",
        "settings_list.section.collapsed=true",
    ),
    (
        "settings_list.field_label",
        "settings_list.field.label=Font size",
    ),
    (
        "settings_list.field_description",
        "settings_list.field.description=visible",
    ),
    (
        "settings_list.control_kind",
        "settings_list.control.kind=Number",
    ),
    (
        "settings_list.control_options",
        "settings_list.control.options=4",
    ),
    (
        "settings_list.custom_control",
        "settings_list.control.custom=button",
    ),
    ("settings_list.set_value", "settings_list.value=changed"),
    ("settings_list.reset", "settings_list.reset=default"),
];

#[path = "visual_interaction_settings_list_options_tests/list_settings_state.rs"]
mod list_settings_state;
use list_settings_state::{page_state, render_state};
