use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::window_interaction::{
    StorybookWindowState, apply_click, apply_clickable_keyboard_activation_for_audit,
    apply_context_click, apply_hover_at, focus_clickable_at_for_audit,
};

use super::{StorybookVisual, palette, preview_detail, storybook_ui_option_contract};

use crate::catalog::StoryPresetLabels;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "modal-overlay";

const OVERLAY_PRESET: usize = 0;

const BACKDROP_PRESET: usize = 1;

const ESCAPE_PRESET: usize = 2;

const FOCUS_PRESET: usize = 3;

const REQUIRED_PRESET_COUNT: usize = 4;

const REQUIRED_OPTION_COUNT: usize = 4;

const COMPONENT_HIT_INSET: usize = 4;

const BODY_DIFF_THRESHOLD: usize = 80;

const DIALOG_X: usize = 38;

const DIALOG_Y: usize = 42;

const DIALOG_SAMPLE_OFFSET: usize = 8;

#[test]
fn modal_overlay_setting_option_updates_dialog_state() {
    assert_settings_page_changes_body(PAGE);
}

#[test]
fn modal_overlay_preview_action_updates_dialog_state() {
    assert_clicked_page_changes_body(PAGE);
}

#[test]
fn modal_overlay_light_and_dark_dialog_uses_theme_surface() {
    assert_dialog_token(DARK_THEME, ThemeSnapshot::dark());
    assert_dialog_token(LIGHT_THEME, ThemeSnapshot::light());
}

fn assert_dialog_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, OVERLAY_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let component = preview_detail::component_action_hit_rect(PAGE);

    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &canvas,
            component.x + DIALOG_X + DIALOG_SAMPLE_OFFSET,
            component.y + DIALOG_Y + DIALOG_SAMPLE_OFFSET
        )
    );
}

#[path = "visual_interaction_modal_overlay_tests/modal_overlay_live.rs"]
mod modal_overlay_live;
