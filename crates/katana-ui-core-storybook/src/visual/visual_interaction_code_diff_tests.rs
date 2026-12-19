use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::{StorybookVisual, palette, preview_detail, render, storybook_ui_option_contract};

use crate::catalog::{StoryCatalog, StoryPresetLabels};

use crate::visual::window_interaction::{
    StorybookWindowState, apply_clickable_keyboard_activation_for_audit,
    apply_code_diff_scroll_sync_for_audit, apply_hover_at, focus_clickable_at_for_audit,
};

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "code-diff";

const MODE_PRESET: usize = 0;

const WHITESPACE_PRESET: usize = 1;

const DIRECTION_PRESET: usize = 2;

const CONTEXT_PRESET: usize = 3;

const ITEM_COUNT_PRESET: usize = 4;

const SCROLL_SYNC_PRESET: usize = 5;

const LANGUAGE_PRESET: usize = 6;

const REQUIRED_PRESET_COUNT: usize = 7;

const REQUIRED_OPTION_COUNT: usize = 7;

const BODY_DIFF_THRESHOLD: usize = 80;

const SURFACE_TOKEN_X: usize = 338;

const SURFACE_TOKEN_Y: usize = 20;

const SURFACE_SAMPLE_X_OFFSET: usize = 120;

const SURFACE_SAMPLE_Y_OFFSET: usize = 12;

fn assert_code_diff_focus_updates_state() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let target = preview_detail::component_action_hit_rect(PAGE);
    let before = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );

    assert!(focus_clickable_at_for_audit(
        &mut state,
        target.x + 1,
        target.y + 1
    ));

    assert_eq!("code_diff_focus", state.screen_state.last_action);
    assert_eq!("code_diff_focused", state.screen_state.last_event);
    assert_eq!("interaction.focused", state.screen_state.last_setting);
    assert_eq!("focus=true", state.screen_state.state_label);
    assert!(state.screen_state.is_button_focused());
    let after = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    assert!(component_body_pixel_diff(PAGE, &before, &after) > BODY_DIFF_THRESHOLD);
}

fn assert_code_diff_keyboard_after_focus_updates_state() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let target = preview_detail::component_action_hit_rect(PAGE);
    assert!(focus_clickable_at_for_audit(
        &mut state,
        target.x + 1,
        target.y + 1
    ));
    let before = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );

    assert!(apply_clickable_keyboard_activation_for_audit(&mut state));

    assert_eq!("code_diff_expand", state.screen_state.last_action);
    assert_eq!("code_diff_block_expanded", state.screen_state.last_event);
    assert_eq!("code_diff.collapsed_block", state.screen_state.last_setting);
    assert_eq!("collapsed=false", state.screen_state.state_label);
    let after = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    assert!(component_body_pixel_diff(PAGE, &before, &after) > BODY_DIFF_THRESHOLD);
}

#[test]
fn code_diff_light_and_dark_surface_token_uses_theme_surface() {
    assert_surface_token(DARK_THEME, ThemeSnapshot::dark());
    assert_surface_token(LIGHT_THEME, ThemeSnapshot::light());
}

fn assert_surface_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, MODE_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let component = preview_detail::component_action_hit_rect(PAGE);

    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &canvas,
            component.x + SURFACE_TOKEN_X + SURFACE_SAMPLE_X_OFFSET,
            component.y + SURFACE_TOKEN_Y + SURFACE_SAMPLE_Y_OFFSET
        )
    );
}

#[path = "visual_interaction_code_diff_tests/code_diff_state.rs"]
mod code_diff_state;
