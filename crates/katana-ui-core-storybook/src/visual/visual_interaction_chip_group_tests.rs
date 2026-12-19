use super::interaction_spec::StorybookInteractionSpec;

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

const PAGE: &str = "chip-group";

const WRAP_PRESET: usize = 0;

const OVERFLOW_PRESET: usize = 1;

const SCROLL_PRESET: usize = 2;

const REORDER_PRESET: usize = 3;

const LABEL_PRESET: usize = 4;

const CHIP_COUNT_PRESET: usize = 5;

const GAP_PRESET: usize = 6;

const AVAILABLE_WIDTH_PRESET: usize = 7;

const TRIGGER_WIDTH_PRESET: usize = 8;

const REQUIRED_PRESET_COUNT: usize = 9;

const REQUIRED_OPTION_COUNT: usize = 9;

const BODY_DIFF_THRESHOLD: usize = 80;

const SURFACE_TOKEN_X: usize = 338;

const SURFACE_TOKEN_Y: usize = 34;

const SURFACE_SAMPLE_X_OFFSET: usize = 120;

const SURFACE_SAMPLE_Y_OFFSET: usize = 12;

const CLICK_OFFSET: usize = 4;

fn assert_group_surface_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, WRAP_PRESET, 0);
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

fn render_state(state: &StorybookWindowState) -> super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        DARK_THEME,
        PAGE,
        state.preset_index,
        state.screen_state.clone(),
    )
}

#[path = "visual_interaction_chip_group_tests/chip_group_overflow.rs"]
mod chip_group_overflow;
