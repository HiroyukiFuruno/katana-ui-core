use super::interaction_spec::StorybookInteractionSpec;

use super::screen_state_tabs::TabsScreenAction;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at, require_some,
};

use super::window_interaction::{StorybookWindowState, apply_click};

use super::{StorybookVisual, dedicated_tabs, palette, preview_detail, render};

use crate::catalog::StoryPresetLabels;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "tabs";

const WORKSPACE_PRESET: usize = 0;

const ADD_CLOSE_PRESET: usize = 1;

const PIN_PRESET: usize = 2;

const MOVE_PRESET: usize = 3;

const GROUP_PRESET: usize = 4;

const OVERFLOW_PRESET: usize = 5;

const ACTIVE_FOLLOW_PRESET: usize = 6;

const REQUIRED_PRESET_COUNT: usize = 17;

const REQUIRED_OPTION_COUNT: usize = 17;

const BODY_DIFF_THRESHOLD: usize = 80;

#[path = "visual_interaction_tabs_context_menu_tests.rs"]
mod context_menu_tests;

#[test]
fn tabs_light_and_dark_strip_uses_theme_surface() {
    assert_strip_token(DARK_THEME, ThemeSnapshot::dark());
    assert_strip_token(LIGHT_THEME, ThemeSnapshot::light());
}

fn assert_strip_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, WORKSPACE_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let component = preview_detail::component_action_hit_rect(PAGE);
    let strip = dedicated_tabs::strip_rect_for_test();

    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &canvas,
            component.x + strip.x + strip.width - 8,
            component.y + strip.y + 10
        )
    );
}

fn click_control(state: &mut StorybookWindowState, action: TabsScreenAction) -> Result<(), String> {
    let component = preview_detail::component_action_hit_rect(PAGE);
    let rect = require_some(
        dedicated_tabs::control_rect_for_test(action),
        "tabs control rect",
    )?;

    assert!(apply_click(
        state,
        component.x + rect.x + 1,
        component.y + rect.y + 1
    ));
    let canvas = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    assert!(
        component_body_pixel_diff(
            PAGE,
            &StorybookVisual.render_preset(DARK_THEME, PAGE, WORKSPACE_PRESET, 0),
            &canvas,
        ) > BODY_DIFF_THRESHOLD
    );
    Ok(())
}

#[path = "visual_interaction_tabs_tests/tab_tabs_assert.rs"]
mod tab_tabs_assert;
use tab_tabs_assert::{tab_order, tabs_state};
