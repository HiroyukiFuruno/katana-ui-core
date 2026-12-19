use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::window_interaction::{StorybookWindowState, apply_click};

use super::{
    StorybookVisual, dedicated_closeable_tab_strip, palette, preview_detail, render,
    storybook_ui_option_contract,
};

use crate::catalog::StoryPresetLabels;

use crate::visual::screen_state_tabs::TabsScreenAction;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "closeable-tab-strip";

const DEFAULT_PRESET: usize = 0;

const OVERFLOW_PRESET: usize = 1;

const PINNED_PRESET: usize = 2;

const GROUPS_PRESET: usize = 3;

const DIRTY_PRESET: usize = 4;

const DRAGGING_PRESET: usize = 5;

const REQUIRED_PRESET_COUNT: usize = 4;

const REQUIRED_OPTION_COUNT: usize = 4;

const BODY_DIFF_THRESHOLD: usize = 80;

const STRIP_X: usize = 30;

const STRIP_Y: usize = 42;

const STRIP_SAMPLE_X_OFFSET: usize = 430;

const STRIP_SAMPLE_Y_OFFSET: usize = 10;

const HORIZONTAL_SCROLL_DELTA: f32 = 96.0;

#[test]
fn closeable_tab_strip_context_menu_uses_real_core_commands() -> Result<(), String> {
    let mut state = closeable_state();
    let component = preview_detail::component_action_hit_rect(PAGE);
    let terminal =
        dedicated_closeable_tab_strip::tab_rect_for_test(&state.screen_state.tabs, "terminal")
            .ok_or_else(|| "terminal tab rect is missing".to_string())?;

    assert!(super::window_interaction::apply_context_click_for_test(
        &mut state,
        component.x + terminal.x + 1,
        component.y + terminal.y + 1,
    ));
    assert_eq!("tab_context_menu", state.screen_state.last_action);
    assert_eq!(
        "closeable_tab_context_menu_opened",
        state.screen_state.last_event
    );
    assert!(
        dedicated_closeable_tab_strip::context_menu_labels_for_test(&state.screen_state.tabs)
            .contains(&"閉じる")
    );

    let menu = dedicated_closeable_tab_strip::context_menu_rect_for_test(&state.screen_state.tabs)
        .ok_or_else(|| "context menu rect is missing".to_string())?;
    assert!(apply_click(
        &mut state,
        component.x + menu.x + 1,
        component.y + menu.y + 1,
    ));
    assert_eq!("tab_context_close", state.screen_state.last_action);
    assert_eq!("closeable_tab_closed", state.screen_state.last_event);
    assert!(
        !state
            .screen_state
            .tabs
            .tabs
            .iter()
            .any(|tab| tab.id == "terminal")
    );
    Ok(())
}

#[test]
fn closeable_tab_strip_live_controls_use_core_tab_actions() -> Result<(), String> {
    assert_closeable_control(
        TabsScreenAction::AddTab,
        "add_tab",
        "closeable_tab_added",
        "notes.md",
    )?;
    assert_closeable_control(
        TabsScreenAction::CloseActive,
        "close_tab",
        "closeable_tab_closed",
        "removed",
    )?;
    assert_closeable_control(
        TabsScreenAction::TogglePinActive,
        "toggle_pin_tab",
        "closeable_tab_pin_changed",
        "toggle",
    )?;
    assert_closeable_control(
        TabsScreenAction::MoveActiveRight,
        "move_tab",
        "closeable_tab_reordered",
        "right",
    )?;
    assert_closeable_control(
        TabsScreenAction::GroupActive,
        "move_to_group",
        "closeable_tab_group_changed",
        "Docs",
    )?;
    assert_closeable_control(
        TabsScreenAction::ToggleOverflow,
        "open_overflow",
        "closeable_tab_overflow_opened",
        "menu",
    )
}

fn assert_strip_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, DEFAULT_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let component = preview_detail::component_action_hit_rect(PAGE);

    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &canvas,
            component.x + STRIP_X + STRIP_SAMPLE_X_OFFSET,
            component.y + STRIP_Y + STRIP_SAMPLE_Y_OFFSET
        )
    );
}

#[path = "visual_interaction_closeable_tab_strip_tests/closeable_strip_tab.rs"]
mod closeable_strip_tab;
use closeable_strip_tab::{assert_closeable_control, closeable_state};
