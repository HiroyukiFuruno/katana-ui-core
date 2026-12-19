use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::{StorybookVisual, palette, preview_detail, render, storybook_ui_option_contract};

use crate::catalog::StoryPresetLabels;

use crate::visual::window_interaction::{
    StorybookWindowState, apply_clickable_keyboard_activation_for_audit, apply_hover_at,
    focus_clickable_at_for_audit,
};

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "accordion";

const CLOSED_PRESET: usize = 0;

const OPEN_PRESET: usize = 1;

const DISABLED_PRESET: usize = 2;

const CONTROLLED_PRESET: usize = 3;

const MULTIPLE_PRESET: usize = 4;

const REQUIRED_PRESET_COUNT: usize = 4;

const REQUIRED_OPTION_COUNT: usize = 4;

const BODY_DIFF_THRESHOLD: usize = 80;

const SURFACE_SAMPLE_X: usize = 210;

const SURFACE_SAMPLE_Y: usize = 46;

fn assert_accordion_disabled_toggle_is_blocked() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };

    state.screen_state.register_accordion_disabled_block();

    assert_eq!("accordion_disabled_block", state.screen_state.last_action);
    assert_eq!("accordion_toggle_ignored", state.screen_state.last_event);
    assert_eq!("accordion.disabled", state.screen_state.last_setting);
    assert_eq!("disabled=true", state.screen_state.state_label);
}

fn assert_accordion_group_toggle_records_multiple_state() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };

    state.screen_state.register_accordion_group_toggle();

    assert_eq!("accordion_group_toggle", state.screen_state.last_action);
    assert_eq!("accordion_group_changed", state.screen_state.last_event);
    assert_eq!("accordion.multiple", state.screen_state.last_setting);
    assert_eq!("open=item-a,item-b", state.screen_state.state_label);
}

#[test]
fn accordion_light_and_dark_header_uses_theme_surface() {
    assert_accordion_surface_token(DARK_THEME, ThemeSnapshot::dark());
    assert_accordion_surface_token(LIGHT_THEME, ThemeSnapshot::light());
}

fn assert_accordion_surface_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, CLOSED_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let component = preview_detail::component_action_hit_rect(PAGE);

    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &canvas,
            component.x + SURFACE_SAMPLE_X,
            component.y + SURFACE_SAMPLE_Y
        )
    );
}

#[path = "visual_interaction_accordion_tests/accordion_state_updates.rs"]
mod accordion_state_updates;
