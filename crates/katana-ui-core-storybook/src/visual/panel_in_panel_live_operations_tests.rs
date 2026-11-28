use super::*;

#[test]
fn panel_live_operations_update_component_state_and_body() {
    let target = preview_detail::component_action_hit_rect(PANEL_PAGE);
    let action_x = target.x + 4;
    let action_y = target.y + 4;
    assert_panel_hover(target, action_x, action_y);
    let mut focus_state = assert_panel_focus(target, action_x, action_y);
    assert_panel_keyboard(target, &mut focus_state);
    assert_panel_resize(target, action_x, action_y);
}

fn assert_panel_hover(target: layout_metrics::LayoutRect, x: usize, y: usize) {
    let mut state = panel_window_state();
    let before = render_panel(Some(state.screen_state.clone()));
    assert!(window_interaction::apply_hover_at(&mut state, x, y));
    let after = render_panel(Some(state.screen_state.clone()));
    assert_eq!("panel_hover", state.screen_state.last_action);
    assert_eq!("panel_hovered", state.screen_state.last_event);
    assert!(state.screen_state.panel.hovered);
    assert!(
        region_pixel_diff(&before, &after, target) > 0,
        "panel hover must repaint the component body"
    );
}

fn assert_panel_focus(
    target: layout_metrics::LayoutRect,
    x: usize,
    y: usize,
) -> window_interaction::StorybookWindowState {
    let mut state = panel_window_state();
    let before = render_panel(Some(state.screen_state.clone()));
    assert!(window_interaction::focus_clickable_at_for_audit(
        &mut state, x, y
    ));
    let after = render_panel(Some(state.screen_state.clone()));
    assert_eq!("panel_focus", state.screen_state.last_action);
    assert_eq!("panel_focused", state.screen_state.last_event);
    assert!(state.screen_state.panel.focused);
    assert!(
        region_pixel_diff(&before, &after, target) > 0,
        "panel focus must repaint the component body"
    );
    state
}

fn assert_panel_keyboard(
    target: layout_metrics::LayoutRect,
    state: &mut window_interaction::StorybookWindowState,
) {
    let before = render_panel(Some(state.screen_state.clone()));
    assert!(window_interaction::apply_clickable_keyboard_activation_for_audit(state));
    let after = render_panel(Some(state.screen_state.clone()));
    assert_eq!("panel_keyboard_scroll", state.screen_state.last_action);
    assert_eq!("panel_scroll_changed", state.screen_state.last_event);
    assert!(
        region_pixel_diff(&before, &after, target) > 0,
        "panel keyboard action must repaint the component body"
    );
}

fn assert_panel_resize(target: layout_metrics::LayoutRect, x: usize, y: usize) {
    let mut state = panel_window_state();
    let before = render_panel(Some(state.screen_state.clone()));
    assert!(window_interaction::apply_panel_resize_for_audit(
        &mut state, x, y
    ));
    let after = render_panel(Some(state.screen_state.clone()));
    assert_eq!("panel_resize", state.screen_state.last_action);
    assert_eq!("panel_resized", state.screen_state.last_event);
    assert!(state.screen_state.panel.resized);
    assert!(
        region_pixel_diff(&before, &after, target) > 0,
        "panel resize must repaint the component body"
    );
}
