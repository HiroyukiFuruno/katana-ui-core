use super::interaction_spec::StorybookInteractionSpec;

use super::render_context::ScenarioContext;

use super::screen_state::StorybookScreenState;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::window_interaction::{
    StorybookWindowState, apply_click, apply_clickable_keyboard_activation_for_audit,
    focus_clickable_at_for_audit,
};

use super::{StorybookVisual, palette, preview_detail, render, storybook_ui_option_contract};

use crate::StoryCatalog;

use crate::catalog::StoryPresetLabels;

use crate::test_assert::KucTestExpect;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "modal";

const NATIVE_PRESET: usize = 0;

const ESCAPE_PRESET: usize = 1;

const FOCUS_PRESET: usize = 2;

const PARENT_BLOCK_PRESET: usize = 3;

const REQUIRED_PRESET_COUNT: usize = 4;

const REQUIRED_OPTION_COUNT: usize = 4;

const BODY_DIFF_THRESHOLD: usize = 80;

const MODAL_BLOCK_COUNT: usize = 4;

const BACKDROP_INDEX: usize = 0;

const DIALOG_INDEX: usize = 1;

const NATIVE_INDEX: usize = 2;

const CLOSE_INDEX: usize = 3;

const DIALOG_X: usize = 38;

const DIALOG_Y: usize = 42;

const DIALOG_SAMPLE_OFFSET: usize = 8;

#[test]
fn modal_setting_option_updates_dialog_state() {
    assert_settings_page_changes_body(PAGE);
}

#[test]
fn modal_preview_action_updates_dialog_state() {
    assert_clicked_page_changes_body(PAGE);
}

#[test]
fn modal_light_and_dark_dialog_uses_theme_surface() {
    assert_dialog_token(DARK_THEME, ThemeSnapshot::dark());
    assert_dialog_token(LIGHT_THEME, ThemeSnapshot::light());
}

fn scenario(screen_state: &StorybookScreenState) -> ScenarioContext<'_> {
    ScenarioContext {
        selected_page: PAGE,
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index: NATIVE_PRESET,
        preset_tab_scroll_x: 0,
        tree_expansion: Default::default(),
        scrollbar_visible: true,
        panel_scroll: Default::default(),
        screen_state,
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
    }
}

fn assert_dialog_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, NATIVE_PRESET, 0);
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

#[path = "visual_interaction_modal_tests/modal_escape_focus.rs"]
mod modal_escape_focus;
