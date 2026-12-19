use super::visual_interaction_test_support::component_body_pixel_diff;

use super::window_interaction::{
    StorybookWindowState, apply_click, apply_clickable_keyboard_activation_for_audit,
    apply_command_palette_escape_for_audit, apply_hover_at, focus_clickable_at_for_audit,
};

use super::{layout_metrics, render, storybook_ui_option_contract};

const DARK_THEME: &str = "dark";

const PAGE: &str = "command-palette";

const PRIMARY_INSTANCE: &str = "command-palette.primary";

const SECONDARY_INSTANCE: &str = "command-palette.secondary";

const COMPONENT_HIT_INSET: usize = 4;

fn assert_command_palette_keyboard_execution(state: &mut StorybookWindowState) {
    let before = render_state(state);
    assert!(apply_clickable_keyboard_activation_for_audit(state));
    let after = render_state(state);
    assert_eq!(
        "command_palette_keyboard_execute",
        state.screen_state.last_action
    );
    assert_eq!(
        "command_palette_result_executed",
        state.screen_state.last_event
    );
    assert_eq!("executed=format", state.screen_state.state_label);
    assert!(component_body_pixel_diff(PAGE, &before, &after) > 0);
}

fn expected_states() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        (
            "command_palette.query",
            "command_palette.query=theme",
            "theme",
        ),
        (
            "command_palette.highlight",
            "command_palette.highlight=2",
            "2",
        ),
        (
            "command_palette.row_count",
            "command_palette.row_count=50",
            "50",
        ),
        (
            "command_palette.provider_group",
            "command_palette.provider_group=workspace/editor/app",
            "workspace/editor/app",
        ),
        (
            "command_palette.shortcut_display",
            "command_palette.shortcut_display=false",
            "false",
        ),
    ]
}

fn click_option(state: &mut StorybookWindowState, setting: &str) -> Result<(), String> {
    let index = option_index(setting)?;
    let row = layout_metrics::inspector_setting_row_hit_rect(index);

    assert!(apply_click(state, row.x + 1, row.y + 1));
    Ok(())
}

fn option_index(setting: &str) -> Result<usize, String> {
    storybook_ui_option_contract::options_for_page(PAGE)
        .iter()
        .position(|option| option.setting == setting)
        .ok_or_else(|| format!("missing command-palette option `{setting}`"))
}

fn page_state() -> StorybookWindowState {
    StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    }
}

fn command_y() -> usize {
    super::preview_detail::component_action_hit_rect(PAGE).y + COMPONENT_HIT_INSET
}

#[path = "visual_interaction_command_palette_options_tests/command_palette_assert.rs"]
mod command_palette_assert;
use command_palette_assert::render_state;
