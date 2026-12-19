use super::visual_interaction_test_support::component_body_pixel_diff;

use super::window_interaction::{
    StorybookWindowState, apply_click, apply_clickable_keyboard_activation_for_audit,
    apply_column_resize_for_audit, apply_hover_at, apply_row_resize_for_audit,
    focus_clickable_at_for_audit,
};

use super::{layout_metrics, preview_detail, render};

const DARK_THEME: &str = "dark";

const ROW_PAGE: &str = "row";

const COLUMN_PAGE: &str = "column";

const ALIGNMENT_OPTION_ROW: usize = 3;

const ROW_DIFF_THRESHOLD: usize = 80;

fn assert_column_focus_and_keyboard(action_x: usize, action_y: usize) {
    let mut focus_state = page_state(COLUMN_PAGE);
    let before_focus = render_layout_window_state(&focus_state);
    assert!(focus_clickable_at_for_audit(
        &mut focus_state,
        action_x,
        action_y
    ));
    let after_focus = render_layout_window_state(&focus_state);
    assert_eq!("column_focus", focus_state.screen_state.last_action);
    assert_eq!("focus", focus_state.screen_state.last_event);
    assert!(focus_state.screen_state.live.layout.focused());
    assert!(
        component_body_pixel_diff(COLUMN_PAGE, &before_focus, &after_focus) > ROW_DIFF_THRESHOLD
    );

    let before_keyboard = render_layout_window_state(&focus_state);
    assert!(apply_clickable_keyboard_activation_for_audit(
        &mut focus_state
    ));
    let after_keyboard = render_layout_window_state(&focus_state);
    assert_eq!(
        "column_keyboard_align",
        focus_state.screen_state.last_action
    );
    assert_eq!("layout_changed", focus_state.screen_state.last_event);
    assert!(
        component_body_pixel_diff(COLUMN_PAGE, &before_keyboard, &after_keyboard)
            > ROW_DIFF_THRESHOLD
    );
}

fn assert_column_resize(action_x: usize, action_y: usize) {
    let mut resize_state = page_state(COLUMN_PAGE);
    let before_resize = render_layout_window_state(&resize_state);
    assert!(apply_column_resize_for_audit(
        &mut resize_state,
        action_x,
        action_y
    ));
    let after_resize = render_layout_window_state(&resize_state);
    assert_eq!("column_resize", resize_state.screen_state.last_action);
    assert_eq!("layout_resized", resize_state.screen_state.last_event);
    assert!(resize_state.screen_state.live.layout.resized());
    assert!(
        component_body_pixel_diff(COLUMN_PAGE, &before_resize, &after_resize) > ROW_DIFF_THRESHOLD
    );
}

#[test]
fn row_inspector_alignment_updates_live_layout_state() {
    assert_layout_inspector_updates_state(
        ROW_PAGE,
        "layout_option_changed",
        "layout_option_changed",
        "row.alignment=center",
    );
}

#[test]
fn column_inspector_alignment_updates_live_layout_state() {
    assert_layout_inspector_updates_state(
        COLUMN_PAGE,
        "layout_option_changed",
        "layout_option_changed",
        "column.alignment=center",
    );
}

fn assert_layout_inspector_updates_state(
    page: &'static str,
    action: &str,
    event: &str,
    state_label: &str,
) {
    let mut state = StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    };
    let setting = layout_metrics::inspector_setting_row_hit_rect(ALIGNMENT_OPTION_ROW);

    assert!(apply_click(&mut state, setting.x + 1, setting.y + 1));
    assert_eq!(1, state.screen_state.settings_revision);
    assert_eq!(ALIGNMENT_OPTION_ROW, state.preset_index);
    assert_eq!(action, state.screen_state.last_action);
    assert_eq!(event, state.screen_state.last_event);
    assert_eq!("alignment", state.screen_state.last_setting);
    assert_eq!("center", state.screen_state.last_setting_value);
    assert_eq!(state_label, state.screen_state.state_label);
}

fn page_state(page: &'static str) -> StorybookWindowState {
    StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    }
}

#[path = "visual_layout_live_tests/row_assert_layout.rs"]
mod row_assert_layout;
use row_assert_layout::render_layout_window_state;
