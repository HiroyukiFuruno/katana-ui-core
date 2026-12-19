use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::window_interaction::{
    StorybookWindowState, apply_click, apply_clickable_keyboard_activation_for_audit,
    apply_hover_at, focus_clickable_at_for_audit,
};

use super::{StorybookVisual, palette, preview_detail, storybook_ui_option_contract};

use crate::catalog::StoryPresetLabels;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "chip";

const LABEL_PRESET: usize = 0;

const LEADING_ICON_PRESET: usize = 1;

const TRAILING_ICON_PRESET: usize = 2;

const VARIANT_PRESET: usize = 3;

const REQUIRED_PRESET_COUNT: usize = 12;

const REQUIRED_OPTION_COUNT: usize = 12;

const BODY_DIFF_THRESHOLD: usize = 80;

const SURFACE_TOKEN_X: usize = 338;

const SURFACE_TOKEN_Y: usize = 34;

const SURFACE_SAMPLE_X_OFFSET: usize = 120;

const SURFACE_SAMPLE_Y_OFFSET: usize = 12;

const CHIP_DISABLED_PRESET: usize = 8;

const CHIP_FOCUS_X_OFFSET: usize = super::dedicated_chip::CHIP_X + 4;

const CHIP_FOCUS_Y_OFFSET: usize = super::dedicated_chip::CHIP_Y + 4;

const CHIP_HOVER_DIFF_THRESHOLD: usize = 24;

fn assert_chip_surface_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, LABEL_PRESET, 0);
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

#[path = "visual_interaction_chip_tests/chip_state_dismiss.rs"]
mod chip_state_dismiss;
