use super::*;

#[test]
fn scroll_area_preview_scroll_offsets_move_inner_rows() {
    let before = render_scroll_area_with_preview_offset(0);
    let after = render_scroll_area_with_preview_offset(32);

    assert!(component_body_pixel_diff(SCROLL_AREA_PAGE, &before, &after) > LAYOUT_DIFF_THRESHOLD);
}

#[test]
fn scroll_area_window_interaction_scroll_updates_preview_state() {
    let mut state = StorybookWindowState {
        selected_page: SCROLL_AREA_PAGE,
        scrollbar_visible: true,
        ..StorybookWindowState::default()
    };
    let before = render_layout_window_state(&state);
    let target = preview_detail::component_action_hit_rect(SCROLL_AREA_PAGE);

    assert!(apply_scroll_delta_at_for_test(
        &mut state,
        target.x + SURFACE_SAMPLE_X_OFFSET,
        target.y + SURFACE_SAMPLE_Y_OFFSET,
        -1.0,
    ));
    assert_eq!(layout_metrics::SCROLL_STEP, state.panel_scroll.preview_y);
    let after = render_layout_window_state(&state);

    assert!(component_body_pixel_diff(SCROLL_AREA_PAGE, &before, &after) > LAYOUT_DIFF_THRESHOLD);
}

#[test]
fn scroll_area_window_interaction_keeps_instance_scroll_state_isolated() {
    let mut state = StorybookWindowState {
        selected_page: SCROLL_AREA_PAGE,
        scrollbar_visible: true,
        ..StorybookWindowState::default()
    };
    let target = preview_detail::component_action_hit_rect(SCROLL_AREA_PAGE);

    state.select_instance(PRIMARY_INSTANCE);
    assert!(apply_scroll_delta_at_for_test(
        &mut state,
        target.x + SURFACE_SAMPLE_X_OFFSET,
        target.y + SURFACE_SAMPLE_Y_OFFSET,
        -1.0,
    ));
    let primary_scroll_y = state.panel_scroll.preview_y;
    let primary_canvas = render_layout_window_state(&state);

    state.select_instance(SECONDARY_INSTANCE);
    assert_eq!(0, state.panel_scroll.preview_y);
    let secondary_canvas = render_layout_window_state(&state);

    state.select_instance(PRIMARY_INSTANCE);
    assert_eq!(primary_scroll_y, state.panel_scroll.preview_y);
    assert!(primary_scroll_y > 0);
    assert!(
        component_body_pixel_diff(SCROLL_AREA_PAGE, &primary_canvas, &secondary_canvas)
            > LAYOUT_DIFF_THRESHOLD
    );
}

pub(super) fn assert_scroll_area_keyboard_operation() {
    let mut keyboard_state = StorybookWindowState {
        selected_page: SCROLL_AREA_PAGE,
        ..StorybookWindowState::default()
    };
    let keyboard_target = preview_detail::component_action_hit_rect(SCROLL_AREA_PAGE);
    assert!(focus_clickable_at_for_audit(
        &mut keyboard_state,
        keyboard_target.x + SURFACE_SAMPLE_X_OFFSET,
        keyboard_target.y + SURFACE_SAMPLE_Y_OFFSET,
    ));
    let before = render_layout_window_state(&keyboard_state);
    assert!(apply_clickable_keyboard_activation_for_audit(
        &mut keyboard_state
    ));
    assert_eq!(
        "scroll_area_keyboard_scroll",
        keyboard_state.screen_state.last_action
    );
    assert_eq!(
        "scroll_area_scrolled",
        keyboard_state.screen_state.last_event
    );
    assert_eq!("keyboard=36", keyboard_state.screen_state.state_label);
    let after = render_layout_window_state(&keyboard_state);
    assert!(component_body_pixel_diff(SCROLL_AREA_PAGE, &before, &after) > LAYOUT_DIFF_THRESHOLD);
}

pub(super) fn render_scroll_area_with_preview_offset(preview_y: usize) -> super::super::Canvas {
    render::render_storybook_canvas_with_options(render::StorybookRenderOptions {
        theme_id: DARK_THEME,
        selected_page: SCROLL_AREA_PAGE,
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index: DEFAULT_PRESET,
        preset_tab_scroll_x: 0,
        scroll_y: 0,
        scrollbar_visible: true,
        panel_scroll: panel_scroll_state::PanelScrollOffsets {
            preview_y,
            ..Default::default()
        },
        tree_expansion: Default::default(),
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
        screen_state: Default::default(),
    })
}

pub(super) fn render_layout_window_state(state: &StorybookWindowState) -> super::super::Canvas {
    render::render_storybook_canvas_with_options(render::StorybookRenderOptions {
        theme_id: state.theme_id,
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
