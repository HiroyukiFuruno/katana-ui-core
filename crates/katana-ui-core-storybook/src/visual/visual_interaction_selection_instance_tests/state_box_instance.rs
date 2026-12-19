use super::*;

#[test]
fn select_box_window_interaction_keeps_instance_state_isolated() {
    let mut state = state_for(SELECT_BOX_PAGE);

    state.select_instance(PRIMARY_INSTANCE);
    click_select_trigger(&mut state);
    click_component_offset(
        &mut state,
        SELECT_BOX_PAGE,
        metrics::TRIGGER_X + metrics::OPTION_ROW_INSET,
        SELECT_DARK_OPTION_Y_OFFSET,
    );
    let primary = state.screen_state.clone();
    let primary_canvas = render_state(&state);
    assert_eq!("select_option", primary.last_action);
    assert_eq!(Some(2), primary.selection.select_selected_index);

    state.select_instance(SECONDARY_INSTANCE);
    assert_eq!("none", state.screen_state.last_action);
    click_rect(
        &mut state,
        dedicated_dod_form_select_live::select_state_read_button_rect(
            component(SELECT_BOX_PAGE).x,
            component(SELECT_BOX_PAGE).y,
        ),
    );
    let secondary_canvas = render_state(&state);
    assert_eq!("select_state_read", state.screen_state.last_action);
    assert_eq!(None, state.screen_state.selection.select_selected_index);

    state.select_instance(PRIMARY_INSTANCE);
    assert_eq!(primary.last_action, state.screen_state.last_action);
    assert_eq!(primary.state_label, state.screen_state.state_label);
    assert!(
        component_body_pixel_diff(SELECT_BOX_PAGE, &primary_canvas, &secondary_canvas)
            > DIFF_THRESHOLD
    );
}

#[test]
fn combo_box_window_interaction_keeps_instance_state_isolated() {
    let mut state = state_for(COMBO_BOX_PAGE);

    state.select_instance(PRIMARY_INSTANCE);
    click_combo_trigger(&mut state);
    click_component_offset(
        &mut state,
        COMBO_BOX_PAGE,
        metrics::TRIGGER_X + metrics::OPTION_ROW_INSET,
        COMBO_TWO_OPTION_Y_OFFSET,
    );
    let primary = state.screen_state.clone();
    let primary_canvas = render_state(&state);
    assert_eq!("combo_select", primary.last_action);
    assert_eq!(Some(1), primary.selection.combo_selected_index);

    state.select_instance(SECONDARY_INSTANCE);
    assert_eq!("none", state.screen_state.last_action);
    click_rect(
        &mut state,
        dedicated_dod_form_combo_live::combo_state_read_button_rect(
            component(COMBO_BOX_PAGE).x,
            component(COMBO_BOX_PAGE).y,
        ),
    );
    let secondary_canvas = render_state(&state);
    assert_eq!("combo_state_read", state.screen_state.last_action);
    assert_eq!(None, state.screen_state.selection.combo_selected_index);

    state.select_instance(PRIMARY_INSTANCE);
    assert_eq!(primary.last_action, state.screen_state.last_action);
    assert_eq!(primary.state_label, state.screen_state.state_label);
    assert!(
        component_body_pixel_diff(COMBO_BOX_PAGE, &primary_canvas, &secondary_canvas)
            > DIFF_THRESHOLD
    );
}

#[test]
fn search_box_window_interaction_keeps_instance_state_isolated() {
    let mut state = state_for(SEARCH_BOX_PAGE);

    state.select_instance(PRIMARY_INSTANCE);
    click_rect(
        &mut state,
        dedicated_dod_form_input_live::search_type_query_button_rect(
            component(SEARCH_BOX_PAGE).x,
            component(SEARCH_BOX_PAGE).y,
        ),
    );
    let primary = state.screen_state.clone();
    let primary_canvas = render_state(&state);
    assert_eq!("search_type_query", primary.last_action);
    assert!(primary.search_box.typed);

    state.select_instance(SECONDARY_INSTANCE);
    assert_eq!("none", state.screen_state.last_action);
    click_rect(
        &mut state,
        dedicated_dod_form_input_live::search_state_read_button_rect(
            component(SEARCH_BOX_PAGE).x,
            component(SEARCH_BOX_PAGE).y,
        ),
    );
    let secondary_canvas = render_state(&state);
    assert_eq!("search_state_read", state.screen_state.last_action);
    assert!(!state.screen_state.search_box.typed);

    state.select_instance(PRIMARY_INSTANCE);
    assert_eq!(primary.last_action, state.screen_state.last_action);
    assert_eq!(primary.state_label, state.screen_state.state_label);
    assert!(
        component_body_pixel_diff(SEARCH_BOX_PAGE, &primary_canvas, &secondary_canvas)
            > DIFF_THRESHOLD
    );
}

pub(super) fn click_select_trigger(state: &mut StorybookWindowState) {
    click_component_offset(
        state,
        SELECT_BOX_PAGE,
        metrics::TRIGGER_X + CLICK_INSET,
        metrics::TRIGGER_Y + CLICK_INSET,
    );
}

pub(super) fn click_combo_trigger(state: &mut StorybookWindowState) {
    click_component_offset(
        state,
        COMBO_BOX_PAGE,
        metrics::TRIGGER_X + CLICK_INSET,
        metrics::TRIGGER_Y + CLICK_INSET,
    );
}

pub(super) fn click_component_offset(
    state: &mut StorybookWindowState,
    page: &'static str,
    x_offset: usize,
    y_offset: usize,
) {
    let rect = preview_detail::component_action_hit_rect(page);
    assert!(apply_click(state, rect.x + x_offset, rect.y + y_offset));
}

pub(super) fn component(page: &'static str) -> LayoutRect {
    preview_detail::component_action_hit_rect(page)
}

pub(super) fn state_for(page: &'static str) -> StorybookWindowState {
    StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    }
}
