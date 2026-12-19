use super::*;

#[test]
fn row_window_interaction_updates_live_layout_state() {
    assert_layout_click_updates_state(
        ROW_PAGE,
        "row_align",
        "layout_changed",
        "alignment=center",
        "callback=layout",
    );
}

#[test]
fn row_live_hover_focus_keyboard_and_resize_update_component_body() {
    let target = preview_detail::component_action_hit_rect(ROW_PAGE);
    let action_x = target.x + 4;
    let action_y = target.y + 4;
    assert_row_hover(action_x, action_y);
    assert_row_focus_and_keyboard(action_x, action_y);
    assert_row_resize(action_x, action_y);
}

pub(super) fn assert_row_hover(action_x: usize, action_y: usize) {
    let mut hover_state = page_state(ROW_PAGE);
    let before_hover = render_layout_window_state(&hover_state);
    assert!(apply_hover_at(&mut hover_state, action_x, action_y));
    let after_hover = render_layout_window_state(&hover_state);
    assert_eq!("row_hover", hover_state.screen_state.last_action);
    assert_eq!("hover_start", hover_state.screen_state.last_event);
    assert!(hover_state.screen_state.live.layout.hovered());
    assert!(component_body_pixel_diff(ROW_PAGE, &before_hover, &after_hover) > ROW_DIFF_THRESHOLD);
}

pub(super) fn assert_row_focus_and_keyboard(action_x: usize, action_y: usize) {
    let mut focus_state = page_state(ROW_PAGE);
    let before_focus = render_layout_window_state(&focus_state);
    assert!(focus_clickable_at_for_audit(
        &mut focus_state,
        action_x,
        action_y
    ));
    let after_focus = render_layout_window_state(&focus_state);
    assert_eq!("row_focus", focus_state.screen_state.last_action);
    assert_eq!("focus", focus_state.screen_state.last_event);
    assert!(focus_state.screen_state.live.layout.focused());
    assert!(component_body_pixel_diff(ROW_PAGE, &before_focus, &after_focus) > ROW_DIFF_THRESHOLD);

    let before_keyboard = render_layout_window_state(&focus_state);
    assert!(apply_clickable_keyboard_activation_for_audit(
        &mut focus_state
    ));
    let after_keyboard = render_layout_window_state(&focus_state);
    assert_eq!("row_keyboard_align", focus_state.screen_state.last_action);
    assert_eq!("layout_changed", focus_state.screen_state.last_event);
    assert!(
        component_body_pixel_diff(ROW_PAGE, &before_keyboard, &after_keyboard) > ROW_DIFF_THRESHOLD
    );
}

pub(super) fn assert_row_resize(action_x: usize, action_y: usize) {
    let mut resize_state = page_state(ROW_PAGE);
    let before_resize = render_layout_window_state(&resize_state);
    assert!(apply_row_resize_for_audit(
        &mut resize_state,
        action_x,
        action_y
    ));
    let after_resize = render_layout_window_state(&resize_state);
    assert_eq!("row_resize", resize_state.screen_state.last_action);
    assert_eq!("layout_resized", resize_state.screen_state.last_event);
    assert!(resize_state.screen_state.live.layout.resized());
    assert!(
        component_body_pixel_diff(ROW_PAGE, &before_resize, &after_resize) > ROW_DIFF_THRESHOLD
    );
}

#[test]
fn column_window_interaction_updates_live_layout_state() {
    assert_layout_click_updates_state(
        COLUMN_PAGE,
        "column_align",
        "layout_changed",
        "alignment=center",
        "callback=layout",
    );
}

#[test]
fn column_live_hover_focus_keyboard_and_resize_update_component_body() {
    let target = preview_detail::component_action_hit_rect(COLUMN_PAGE);
    let action_x = target.x + 4;
    let action_y = target.y + 4;
    assert_column_hover(action_x, action_y);
    assert_column_focus_and_keyboard(action_x, action_y);
    assert_column_resize(action_x, action_y);
}

pub(super) fn assert_column_hover(action_x: usize, action_y: usize) {
    let mut hover_state = page_state(COLUMN_PAGE);
    let before_hover = render_layout_window_state(&hover_state);
    assert!(apply_hover_at(&mut hover_state, action_x, action_y));
    let after_hover = render_layout_window_state(&hover_state);
    assert_eq!("column_hover", hover_state.screen_state.last_action);
    assert_eq!("hover_start", hover_state.screen_state.last_event);
    assert!(hover_state.screen_state.live.layout.hovered());
    assert!(
        component_body_pixel_diff(COLUMN_PAGE, &before_hover, &after_hover) > ROW_DIFF_THRESHOLD
    );
}

pub(super) fn assert_layout_click_updates_state(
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

    assert!(component_body_pixel_diff(page, &before, &after) > ROW_DIFF_THRESHOLD);
}

pub(super) fn render_layout_window_state(state: &StorybookWindowState) -> super::super::Canvas {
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
