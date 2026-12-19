use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::window_interaction::{StorybookWindowState, apply_click};

use super::{
    StorybookVisual, dedicated_context_menu_popup, palette, preview_detail, render,
    storybook_ui_option_contract,
};

use crate::catalog::StoryPresetLabels;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "context-menu";

const EDITOR_PRESET: usize = 0;

const EXPLORER_PRESET: usize = 1;

const TAB_BAR_PRESET: usize = 2;

const ICON_SHORTCUT_PRESET: usize = 4;

const REQUIRED_PRESET_COUNT: usize = 4;

const REQUIRED_OPTION_COUNT: usize = 4;

const BODY_DIFF_THRESHOLD: usize = 80;

const MENU_X: usize = 128;

const MENU_Y: usize = 30;

const MENU_SAMPLE_OFFSET: usize = 4;

const PRIMARY_INSTANCE: &str = "context-menu.primary";

const SECONDARY_INSTANCE: &str = "context-menu.secondary";

fn assert_context_menu_open(state: &mut StorybookWindowState, x: usize, y: usize) {
    assert!(super::window_interaction::apply_context_click_for_test(
        state,
        x + 1,
        y + 1,
    ));
    assert_eq!("context_menu_open", state.screen_state.last_action);
    assert_eq!("context_menu_opened", state.screen_state.last_event);
}

#[test]
fn context_menu_light_and_dark_panel_uses_theme_panel() {
    assert_menu_panel_token(DARK_THEME, ThemeSnapshot::dark());
    assert_menu_panel_token(LIGHT_THEME, ThemeSnapshot::light());
}

fn assert_menu_panel_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, EDITOR_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let component = preview_detail::component_action_hit_rect(PAGE);

    assert_eq!(
        Some(colors.panel),
        pixel_at(
            &canvas,
            component.x + MENU_X + MENU_SAMPLE_OFFSET,
            component.y + MENU_Y + MENU_SAMPLE_OFFSET
        )
    );
}

#[path = "visual_interaction_context_menu_tests/context_menu_state.rs"]
mod context_menu_state;
