use super::visual_interaction_test_support::component_body_pixel_diff;

use super::window_interaction::{
    StorybookWindowState, apply_click, apply_clickable_keyboard_activation_for_audit,
    apply_grid_resize_for_audit, apply_hover_at, apply_stack_resize_for_audit,
    focus_clickable_at_for_audit,
};

use super::{preview_detail, render};

const DARK_THEME: &str = "dark";

const STACK_PAGE: &str = "stack";

const GRID_PAGE: &str = "grid";

const LAYOUT_DIFF_THRESHOLD: usize = 80;

const ACTION_OFFSET: usize = 4;

fn assert_layout_hover_and_focus(
    page: &'static str,
    action_x: usize,
    action_y: usize,
    hover_action: &str,
    focus_action: &str,
) -> StorybookWindowState {
    let mut hover_state = page_state(page);
    let before_hover = render_layout_window_state(&hover_state);
    assert!(apply_hover_at(&mut hover_state, action_x, action_y));
    assert_eq!(hover_action, hover_state.screen_state.last_action);
    assert_eq!("hover_start", hover_state.screen_state.last_event);
    assert!(hover_state.screen_state.live.layout.hovered());
    assert!(
        component_body_pixel_diff(
            page,
            &before_hover,
            &render_layout_window_state(&hover_state)
        ) > LAYOUT_DIFF_THRESHOLD
    );

    let mut focus_state = page_state(page);
    let before_focus = render_layout_window_state(&focus_state);
    assert!(focus_clickable_at_for_audit(
        &mut focus_state,
        action_x,
        action_y
    ));
    assert_eq!(focus_action, focus_state.screen_state.last_action);
    assert_eq!("focus", focus_state.screen_state.last_event);
    assert!(focus_state.screen_state.live.layout.focused());
    assert!(
        component_body_pixel_diff(
            page,
            &before_focus,
            &render_layout_window_state(&focus_state)
        ) > LAYOUT_DIFF_THRESHOLD
    );
    focus_state
}

#[path = "visual_layout_live_stack_grid_tests/layout_state_live.rs"]
mod layout_state_live;
use layout_state_live::{page_state, render_layout_window_state};
