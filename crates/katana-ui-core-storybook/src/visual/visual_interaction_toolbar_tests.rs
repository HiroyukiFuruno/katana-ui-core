use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::window_interaction::{
    StorybookCursorStyle, StorybookWindowState, apply_click,
    apply_clickable_keyboard_activation_for_audit, apply_hover_at, cursor_style_at_for_test,
    focus_clickable_at_for_audit,
};

use super::{
    StorybookVisual, dedicated_toolbar, palette, preview_detail, render,
    storybook_ui_option_contract,
};

use crate::StoryCatalog;

use crate::catalog::StoryPresetLabels;

use crate::test_assert::KucTestExpect;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "toolbar";

const SPLIT_PRESET: usize = 1;

const REQUIRED_PRESET_COUNT: usize = 18;

const REQUIRED_OPTION_COUNT: usize = 18;

const BODY_DIFF_THRESHOLD: usize = 80;

const BAR_X: usize = 44;

const BAR_Y: usize = 42;

const BAR_SAMPLE_X_OFFSET: usize = 382;

const BAR_SAMPLE_Y_OFFSET: usize = 8;

const SAVE_ACTION_INDEX: usize = 0;

const HOVER_BORDER_SAMPLE_X_OFFSET: usize = 8;

#[test]
fn toolbar_presets_render_distinct_overflow_split_display_density_and_accelerator_states() {
    let canvases = (0..REQUIRED_PRESET_COUNT)
        .map(|preset| StorybookVisual.render_preset(DARK_THEME, PAGE, preset, 0))
        .collect::<Vec<_>>();

    for index in 1..canvases.len() {
        assert!(
            component_body_pixel_diff(PAGE, &canvases[index - 1], &canvases[index])
                > BODY_DIFF_THRESHOLD,
            "toolbar preset {index} did not repaint the component body"
        );
    }
}

#[test]
fn toolbar_story_connects_core_overflow_and_split_logs() {
    let examples = StoryCatalog.examples();
    let story = examples
        .iter()
        .find(|example| example.page == PAGE)
        .kuc_expect("toolbar story exists");

    assert!(story.callback_logs.iter().any(|callback| {
        callback.action == "toolbar_overflow_plan" && callback.after.contains("search")
    }));
    assert!(story.callback_logs.iter().any(|callback| {
        callback.action == "toolbar_split_open" && callback.after.contains("split_dropdown_opened")
    }));
}

#[test]
fn toolbar_light_and_dark_bar_uses_theme_surface() {
    assert_bar_token(DARK_THEME, ThemeSnapshot::dark());
    assert_bar_token(LIGHT_THEME, ThemeSnapshot::light());
}

fn assert_bar_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, SPLIT_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let component = preview_detail::component_action_hit_rect(PAGE);

    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &canvas,
            component.x + BAR_X + BAR_SAMPLE_X_OFFSET,
            component.y + BAR_Y + BAR_SAMPLE_Y_OFFSET
        )
    );
}

#[path = "visual_interaction_toolbar_tests/toolbar_state_action.rs"]
mod toolbar_state_action;
