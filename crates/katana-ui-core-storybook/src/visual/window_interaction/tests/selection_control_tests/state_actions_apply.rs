use super::*;

#[test]
fn select_box_control_buttons_apply_expected_actions_and_state_changes() {
    let mut state = state_for(SELECT_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(SELECT_BOX_PAGE);
    let read = dedicated_dod_form_select_live::select_state_read_button_rect(rect.x, rect.y);
    let open = dedicated_dod_form_select_live::select_open_button_rect(rect.x, rect.y);
    let close = dedicated_dod_form_select_live::select_close_button_rect(rect.x, rect.y);
    let reset = dedicated_dod_form_select_live::select_reset_button_rect(rect.x, rect.y);

    assert!(apply_click(
        &mut state,
        read.x + CLICK_CENTER,
        read.y + CLICK_CENTER
    ));
    assert_eq!("select_state_read", state.screen_state.last_action);
    assert_eq!("select_state_read", state.screen_state.last_event);
    assert_eq!("open=false selected=none", state.screen_state.state_label);

    assert!(apply_click(
        &mut state,
        open.x + CLICK_CENTER,
        open.y + CLICK_CENTER
    ));
    assert_eq!("select_open", state.screen_state.last_action);
    assert_eq!("open", state.screen_state.last_event);
    assert_eq!("open=true", state.screen_state.state_label);
    assert!(state.screen_state.selection.select_open);

    assert!(apply_click(
        &mut state,
        close.x + CLICK_CENTER,
        close.y + CLICK_CENTER
    ));
    assert_eq!("select_close", state.screen_state.last_action);
    assert_eq!("close", state.screen_state.last_event);
    assert_eq!("open=false", state.screen_state.state_label);
    assert!(!state.screen_state.selection.select_open);

    assert!(apply_click(
        &mut state,
        open.x + CLICK_CENTER,
        open.y + CLICK_CENTER
    ));
    assert!(apply_click(
        &mut state,
        rect.x + OPTION_X_OFFSET,
        rect.y + SELECT_DARK_OPTION_Y_OFFSET
    ));
    assert_eq!("selected=dark", state.screen_state.state_label);

    assert!(apply_click(
        &mut state,
        reset.x + CLICK_CENTER,
        reset.y + CLICK_CENTER
    ));
    assert_eq!("select_reset", state.screen_state.last_action);
    assert_eq!("select_reset", state.screen_state.last_event);
    assert_eq!("selected=none", state.screen_state.state_label);
    assert_eq!(None, state.screen_state.selection.select_selected_index);
    assert!(!state.screen_state.selection.select_open);
}

#[test]
fn combo_box_control_buttons_apply_expected_actions_and_state_changes() {
    let mut state = state_for(COMBO_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(COMBO_BOX_PAGE);
    let read = dedicated_dod_form_combo_live::combo_state_read_button_rect(rect.x, rect.y);
    let filter = dedicated_dod_form_combo_live::combo_filter_button_rect(rect.x, rect.y);
    let select = dedicated_dod_form_combo_live::combo_select_button_rect(rect.x, rect.y);
    let reset = dedicated_dod_form_combo_live::combo_reset_button_rect(rect.x, rect.y);

    assert!(apply_click(
        &mut state,
        read.x + CLICK_CENTER,
        read.y + CLICK_CENTER
    ));
    assert_eq!("combo_state_read", state.screen_state.last_action);
    assert_eq!("combo_state_read", state.screen_state.last_event);
    assert_eq!(
        "open=false query=empty selected=none",
        state.screen_state.state_label
    );

    assert!(apply_click(
        &mut state,
        filter.x + CLICK_CENTER,
        filter.y + CLICK_CENTER
    ));
    assert_eq!("combo_filter", state.screen_state.last_action);
    assert_eq!("combo_filtered", state.screen_state.last_event);
    assert_eq!("query=tw", state.screen_state.state_label);
    assert!(state.screen_state.selection.combo_open);
    assert!(state.screen_state.selection.combo_filtered);

    assert!(apply_click(
        &mut state,
        select.x + CLICK_CENTER,
        select.y + CLICK_CENTER
    ));
    assert_eq!("combo_select", state.screen_state.last_action);
    assert_eq!("combo_selected", state.screen_state.last_event);
    assert_eq!("selected=two", state.screen_state.state_label);
    assert_eq!(Some(1), state.screen_state.selection.combo_selected_index);
    assert!(!state.screen_state.selection.combo_open);

    assert!(apply_click(
        &mut state,
        reset.x + CLICK_CENTER,
        reset.y + CLICK_CENTER
    ));
    assert_eq!("combo_reset", state.screen_state.last_action);
    assert_eq!("combo_reset", state.screen_state.last_event);
    assert_eq!("query=empty selected=none", state.screen_state.state_label);
    assert_eq!(None, state.screen_state.selection.combo_selected_index);
    assert!(!state.screen_state.selection.combo_open);
    assert!(!state.screen_state.selection.combo_filtered);
}

#[test]
fn selection_list_row_click_updates_list_state_and_component_body() {
    let mut state = state_for(SELECTION_LIST_PAGE);
    let rect = preview_detail::component_action_hit_rect(SELECTION_LIST_PAGE);
    let before = render_state(&state);

    assert_eq!(
        None,
        state.screen_state.selection.selection_list_selected_index
    );
    assert!(apply_click(
        &mut state,
        rect.x + sc::TRIGGER_X + sc::OPTION_ROW_INSET,
        rect.y
            + sc::SELECTION_LIST_Y
            + sc::SELECTION_LIST_ROW_HEIGHT
            + sc::SELECTION_LIST_ROW_HEIGHT / 2,
    ));
    assert_eq!(
        Some(1),
        state.screen_state.selection.selection_list_selected_index
    );
    assert_eq!("selection_list_select_row", state.screen_state.last_action);
    assert_eq!("select_box_selected", state.screen_state.last_event);
    assert_eq!(
        "single=1 multi=none focus=1",
        state.screen_state.state_label
    );
    assert!(
        component_body_pixel_diff(SELECTION_LIST_PAGE, &before, &render_state(&state))
            > COMPONENT_BODY_DIFF_THRESHOLD
    );
}
