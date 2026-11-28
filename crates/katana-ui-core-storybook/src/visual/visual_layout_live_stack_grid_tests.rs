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

#[test]
fn stack_window_interaction_updates_live_layout_state() {
    assert_layout_click_updates_state(
        STACK_PAGE,
        "stack_reorder",
        "z_order_changed",
        "z_order=2",
        "callback=stack",
    );
}

#[test]
fn stack_live_hover_focus_keyboard_and_resize_update_component_body() {
    assert_layout_auxiliary_interactions(
        STACK_PAGE,
        "stack_hover",
        "stack_focus",
        "stack_keyboard_reorder",
        "z_order_changed",
        apply_stack_resize_for_audit,
        "stack_resize",
    );
}

#[test]
fn grid_window_interaction_updates_live_layout_state() {
    assert_layout_click_updates_state(
        GRID_PAGE,
        "grid_select",
        "grid_cell_selected",
        "selected=1",
        "callback=grid",
    );
}

#[test]
fn grid_live_hover_focus_keyboard_and_resize_update_component_body() {
    assert_layout_auxiliary_interactions(
        GRID_PAGE,
        "grid_hover",
        "grid_focus",
        "grid_keyboard_select",
        "grid_cell_selected",
        apply_grid_resize_for_audit,
        "grid_resize",
    );
}

fn assert_layout_auxiliary_interactions(
    page: &'static str,
    hover_action: &str,
    focus_action: &str,
    keyboard_action: &str,
    keyboard_event: &str,
    resize: impl FnOnce(&mut StorybookWindowState, usize, usize) -> bool,
    resize_action: &str,
) {
    let target = preview_detail::component_action_hit_rect(page);
    let action_x = target.x + ACTION_OFFSET;
    let action_y = target.y + ACTION_OFFSET;
    let mut focus_state =
        assert_layout_hover_and_focus(page, action_x, action_y, hover_action, focus_action);
    assert_layout_keyboard(page, &mut focus_state, keyboard_action, keyboard_event);
    assert_layout_resize(page, action_x, action_y, resize, resize_action);
}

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

fn assert_layout_keyboard(
    page: &str,
    state: &mut StorybookWindowState,
    expected_action: &str,
    expected_event: &str,
) {
    let before = render_layout_window_state(state);
    assert!(apply_clickable_keyboard_activation_for_audit(state));
    assert_eq!(expected_action, state.screen_state.last_action);
    assert_eq!(expected_event, state.screen_state.last_event);
    assert!(
        component_body_pixel_diff(page, &before, &render_layout_window_state(state))
            > LAYOUT_DIFF_THRESHOLD
    );
}

fn assert_layout_resize(
    page: &'static str,
    action_x: usize,
    action_y: usize,
    resize: impl FnOnce(&mut StorybookWindowState, usize, usize) -> bool,
    expected_action: &str,
) {
    let mut state = page_state(page);
    let before = render_layout_window_state(&state);
    assert!(resize(&mut state, action_x, action_y));
    assert_eq!(expected_action, state.screen_state.last_action);
    assert_eq!("layout_resized", state.screen_state.last_event);
    assert!(state.screen_state.live.layout.resized());
    assert!(
        component_body_pixel_diff(page, &before, &render_layout_window_state(&state))
            > LAYOUT_DIFF_THRESHOLD
    );
}

fn assert_layout_click_updates_state(
    page: &'static str,
    action: &str,
    event: &str,
    state_label: &str,
    callback: &str,
) {
    let mut state = StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    };
    let before = render_layout_window_state(&state);
    let target = preview_detail::component_action_hit_rect(page);

    assert!(apply_click(&mut state, target.x + 1, target.y + 1));
    assert_eq!(1, state.screen_state.action_count);
    assert_eq!(action, state.screen_state.last_action);
    assert_eq!(event, state.screen_state.last_event);
    assert_eq!(state_label, state.screen_state.state_label);
    assert_eq!(callback, state.screen_state.live.layout.callback());
    let after = render_layout_window_state(&state);

    assert!(component_body_pixel_diff(page, &before, &after) > LAYOUT_DIFF_THRESHOLD);
}

fn render_layout_window_state(state: &StorybookWindowState) -> super::Canvas {
    render::render_storybook_canvas_with_options(render::StorybookRenderOptions {
        theme_id: DARK_THEME,
        selected_page: state.selected_page,
        selected_instance_id: state.selected_instance_id,
        preset_index: state.preset_index,
        preset_tab_scroll_x: state.preset_tab_scroll_x,
        scroll_y: state.scroll_y,
        scrollbar_visible: state.scrollbar_visible,
        panel_scroll: state.panel_scroll,
        tree_expansion: state.tree_expansion,
        show_navigation_lines: state.show_navigation_lines,
        show_navigation_text_connectors: state.show_navigation_text_connectors,
        screen_state: state.screen_state.clone(),
    })
}

fn page_state(page: &'static str) -> StorybookWindowState {
    StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    }
}
