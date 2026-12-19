use super::visual_interaction_test_support::component_body_pixel_diff;

use super::window_interaction::{
    StorybookWindowState, apply_click, apply_clickable_keyboard_activation_for_audit,
    apply_hover_at, apply_scroll_area_drag_for_audit, apply_scroll_area_resize_for_audit,
    apply_scroll_area_scroll_for_audit, apply_scroll_delta_at_for_test,
    focus_clickable_at_for_audit,
};

use super::{
    dedicated_dod_layout_scroll_area, layout_metrics, panel_scroll_state, preview_detail, render,
};

const DARK_THEME: &str = "dark";

const SCROLL_AREA_PAGE: &str = "scroll-area";

const PRIMARY_INSTANCE: &str = "scroll-area.primary";

const SECONDARY_INSTANCE: &str = "scroll-area.secondary";

const DEFAULT_PRESET: usize = 0;

const LAYOUT_DIFF_THRESHOLD: usize = 80;

const SURFACE_SAMPLE_X_OFFSET: usize = 20;

const SURFACE_SAMPLE_Y_OFFSET: usize = 42;

#[test]
fn scroll_area_live_operations_update_core_scroll_state_and_body() {
    assert_scroll_area_live_operation(
        "scroll_area_scroll",
        apply_scroll_area_scroll_for_audit,
        "scroll_area_scroll",
        "scroll_area_scrolled",
        "scroll=48",
    );
    assert_scroll_area_live_operation(
        "scroll_area_drag",
        apply_scroll_area_drag_for_audit,
        "scroll_area_drag_thumb",
        "scroll_area_scrolled",
        "drag=72",
    );
    assert_scroll_area_live_operation(
        "scroll_area_hover",
        apply_hover_at,
        "scroll_area_hover",
        "hover_start",
        "hover=viewport",
    );
    assert_scroll_area_live_operation(
        "scroll_area_focus",
        focus_clickable_at_for_audit,
        "scroll_area_focus",
        "focus",
        "focus=viewport",
    );

    assert_scroll_area_keyboard_operation();

    assert_scroll_area_live_operation(
        "scroll_area_resize",
        apply_scroll_area_resize_for_audit,
        "scrollbar_visibility_changed",
        "scroll_area_resized",
        "resize=viewport",
    );
}

#[test]
fn scroll_area_visible_affordances_route_window_clicks_to_core_actions() {
    let mut drag_state = StorybookWindowState {
        selected_page: SCROLL_AREA_PAGE,
        ..StorybookWindowState::default()
    };
    let origin = preview_detail::component_action_hit_rect(SCROLL_AREA_PAGE);
    let thumb = dedicated_dod_layout_scroll_area::scrollbar_drag_rect(origin.x, origin.y);

    assert!(apply_click(&mut drag_state, thumb.x + 1, thumb.y + 1));
    assert_eq!(
        "scroll_area_drag_thumb",
        drag_state.screen_state.last_action
    );
    assert_eq!("scroll_area_scrolled", drag_state.screen_state.last_event);
    assert_eq!("drag=72", drag_state.screen_state.state_label);

    let mut resize_state = StorybookWindowState {
        selected_page: SCROLL_AREA_PAGE,
        ..StorybookWindowState::default()
    };
    let resize = dedicated_dod_layout_scroll_area::resize_handle_rect(origin.x, origin.y);

    assert!(apply_click(&mut resize_state, resize.x + 1, resize.y + 1));
    assert_eq!(
        "scrollbar_visibility_changed",
        resize_state.screen_state.last_action
    );
    assert_eq!("scroll_area_resized", resize_state.screen_state.last_event);
    assert_eq!("resize=viewport", resize_state.screen_state.state_label);
}

fn assert_scroll_area_live_operation(
    label: &str,
    operation: impl FnOnce(&mut StorybookWindowState, usize, usize) -> bool,
    expected_action: &str,
    expected_event: &str,
    expected_state: &str,
) {
    let mut state = StorybookWindowState {
        selected_page: SCROLL_AREA_PAGE,
        ..StorybookWindowState::default()
    };
    let before = render_layout_window_state(&state);
    let target = preview_detail::component_action_hit_rect(SCROLL_AREA_PAGE);

    assert!(
        operation(
            &mut state,
            target.x + SURFACE_SAMPLE_X_OFFSET,
            target.y + SURFACE_SAMPLE_Y_OFFSET,
        ),
        "{label} should be handled"
    );
    assert_eq!(
        expected_action, state.screen_state.last_action,
        "{label} action"
    );
    assert_eq!(
        expected_event, state.screen_state.last_event,
        "{label} event"
    );
    assert_eq!(
        expected_state, state.screen_state.state_label,
        "{label} state"
    );
    let after = render_layout_window_state(&state);

    assert!(
        component_body_pixel_diff(SCROLL_AREA_PAGE, &before, &after) > LAYOUT_DIFF_THRESHOLD,
        "{label} should update the scroll-area component body"
    );
}

#[path = "visual_layout_scroll_split_tests/area_scroll_preview.rs"]
mod area_scroll_preview;
use area_scroll_preview::{assert_scroll_area_keyboard_operation, render_layout_window_state};
