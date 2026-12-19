use super::interaction_spec::StorybookInteractionSpec;

use super::screen_state::StorybookScreenState;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::window_interaction::{
    StorybookWindowState, apply_click, apply_clickable_keyboard_activation_for_audit,
    apply_hover_at, focus_clickable_at_for_audit,
};

use super::{StorybookVisual, palette, preview_detail, render, storybook_ui_option_contract};

use crate::catalog::StoryPresetLabels;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "empty-state";

const EXPLORER_PRESET: usize = 0;

const SEARCH_PRESET: usize = 1;

const CLEAN_PRESET: usize = 2;

const HISTORY_PRESET: usize = 3;

const ERROR_PRESET: usize = 4;

const HEADING_PRESET: usize = 5;

const BODY_PRESET: usize = 6;

const ICON_PRESET: usize = 7;

const ILLUSTRATION_PRESET: usize = 8;

const REQUIRED_PRESET_COUNT: usize = 9;

const REQUIRED_OPTION_COUNT: usize = 8;

const BODY_DIFF_THRESHOLD: usize = 80;

const SURFACE_TOKEN_X: usize = 338;

const SURFACE_TOKEN_Y: usize = 34;

const SURFACE_SAMPLE_X_OFFSET: usize = 120;

const SURFACE_SAMPLE_Y_OFFSET: usize = 12;

#[test]
fn empty_state_presets_render_distinct_empty_clean_history_and_error_states() {
    let explorer = StorybookVisual.render_preset(DARK_THEME, PAGE, EXPLORER_PRESET, 0);
    let search = StorybookVisual.render_preset(DARK_THEME, PAGE, SEARCH_PRESET, 0);
    let clean = StorybookVisual.render_preset(DARK_THEME, PAGE, CLEAN_PRESET, 0);
    let history = StorybookVisual.render_preset(DARK_THEME, PAGE, HISTORY_PRESET, 0);
    let error = StorybookVisual.render_preset(DARK_THEME, PAGE, ERROR_PRESET, 0);
    let heading = StorybookVisual.render_preset(DARK_THEME, PAGE, HEADING_PRESET, 0);
    let body = StorybookVisual.render_preset(DARK_THEME, PAGE, BODY_PRESET, 0);
    let icon = StorybookVisual.render_preset(DARK_THEME, PAGE, ICON_PRESET, 0);
    let illustration = StorybookVisual.render_preset(DARK_THEME, PAGE, ILLUSTRATION_PRESET, 0);

    assert!(component_body_pixel_diff(PAGE, &explorer, &search) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &search, &clean) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &clean, &history) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &history, &error) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &error, &heading) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &heading, &body) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &body, &icon) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &icon, &illustration) > BODY_DIFF_THRESHOLD);
}

fn assert_empty_state_surface_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, EXPLORER_PRESET, 0);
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

#[path = "visual_interaction_empty_state_tests/state_empty_action.rs"]
mod state_empty_action;
