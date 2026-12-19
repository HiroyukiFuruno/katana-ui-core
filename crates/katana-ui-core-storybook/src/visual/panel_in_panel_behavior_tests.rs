use super::{
    Canvas, layout_metrics, palette, panel_screen_state, preview_detail, render, screen_state,
    scrollbar, storybook_ui_option_contract, window_interaction,
};

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const PANEL_PAGE: &str = "panel";

const VERTICAL_PRESET: usize = 1;

const HORIZONTAL_PRESET: usize = 2;

const SCROLLBAR_PRESET: usize = 3;

const NESTED_PRESET: usize = 4;

const PANEL_DIFF_THRESHOLD: usize = 1_800;

const PREVIEW_SLOT_X: usize = 174;

const PREVIEW_SLOT_Y: usize = 64;

const PREVIEW_SLOT_WIDTH: usize = 296;

const PREVIEW_SLOT_HEIGHT: usize = 192;

const CHILD_SCROLLBAR_RIGHT_INSET: usize = 12;

const CHILD_SCROLLBAR_TOP_INSET: usize = 8;

const CHILD_SCROLLBAR_TRACK_WIDTH: usize = 5;

const CHILD_SCROLLBAR_VERTICAL_INSET: usize = 16;

#[test]
fn panel_right_inspector_click_toggles_panel_scrollbar_setting() {
    let mut state = window_interaction::StorybookWindowState {
        selected_page: PANEL_PAGE,
        preset_index: NESTED_PRESET,
        ..window_interaction::StorybookWindowState::default()
    };
    let setting = layout_metrics::panel_scrollbar_off_rect();

    assert!(window_interaction::apply_click(
        &mut state,
        setting.x + 1,
        setting.y + 1
    ));
    assert!(
        !state
            .screen_state
            .panel
            .child(panel_screen_state::PanelChildKey::Preview)
            .scrollbar_visible
    );
    assert_eq!(
        "panel.scrollbar_visibility",
        state.screen_state.last_setting
    );
}

#[path = "panel_in_panel_live_operations_tests.rs"]
mod live_operations_tests;

fn panel_window_state() -> window_interaction::StorybookWindowState {
    window_interaction::StorybookWindowState {
        selected_page: PANEL_PAGE,
        preset_index: NESTED_PRESET,
        ..window_interaction::StorybookWindowState::default()
    }
}

fn region_pixel_diff(before: &Canvas, after: &Canvas, rect: layout_metrics::LayoutRect) -> usize {
    let mut diff = 0;
    for current_y in rect.y..rect.bottom() {
        for current_x in rect.x..rect.right() {
            let index = current_y * before.width() + current_x;
            if before.pixels()[index] != after.pixels()[index] {
                diff += 1;
            }
        }
    }
    diff
}

fn first_color_y(canvas: &Canvas, rect: layout_metrics::LayoutRect, color: u32) -> usize {
    for current_y in rect.y..rect.bottom() {
        for current_x in rect.x..rect.right() {
            if pixel_at(canvas, current_x, current_y) == Some(color) {
                return current_y;
            }
        }
    }
    0
}

#[path = "panel_in_panel_behavior_tests/panel_scrollbar_hidden.rs"]
mod panel_scrollbar_hidden;
use panel_scrollbar_hidden::{pixel_at, render_panel};
