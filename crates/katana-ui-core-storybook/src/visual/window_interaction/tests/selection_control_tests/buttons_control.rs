use super::*;

#[test]
fn combo_box_hit_target_includes_trigger_option_and_control_buttons() {
    let mut state = state_for(COMBO_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(COMBO_BOX_PAGE);
    let trigger = LayoutRect::new(
        rect.x + sc::TRIGGER_X,
        rect.y + sc::TRIGGER_Y,
        sc::TRIGGER_WIDTH,
        sc::TRIGGER_HEIGHT,
    );
    let option_label_x = rect.x + sc::TRIGGER_X + sc::TEXT_X;
    let option_label_y = rect.y + sc::COMBO_OPTIONS_Y + CLICK_CENTER;
    let read = dedicated_dod_form_combo_live::combo_state_read_button_rect(rect.x, rect.y);
    let filter = dedicated_dod_form_combo_live::combo_filter_button_rect(rect.x, rect.y);
    let select = dedicated_dod_form_combo_live::combo_select_button_rect(rect.x, rect.y);
    let reset = dedicated_dod_form_combo_live::combo_reset_button_rect(rect.x, rect.y);

    assert!(rect.contains(trigger.x + CLICK_CENTER, trigger.y + CLICK_CENTER));
    assert!(!read.overlaps(filter));
    assert!(!filter.overlaps(select));
    assert!(!select.overlaps(reset));

    assert!(apply_click(
        &mut state,
        read.x + CLICK_CENTER,
        read.y + CLICK_CENTER
    ));
    assert_eq!("combo_state_read", state.screen_state.last_action);
    assert!(apply_click(
        &mut state,
        filter.x + CLICK_CENTER,
        filter.y + CLICK_CENTER
    ));
    assert_eq!("combo_filter", state.screen_state.last_action);
    assert!(apply_click(
        &mut state,
        select.x + CLICK_CENTER,
        select.y + CLICK_CENTER
    ));
    assert_eq!("combo_select", state.screen_state.last_action);
    assert!(apply_click(
        &mut state,
        reset.x + CLICK_CENTER,
        reset.y + CLICK_CENTER
    ));
    assert_eq!("combo_reset", state.screen_state.last_action);

    assert!(apply_click(
        &mut state,
        trigger.x + CLICK_CENTER,
        trigger.y + CLICK_CENTER
    ));
    assert!(apply_click(&mut state, option_label_x, option_label_y));
    assert_eq!("combo_select", state.screen_state.last_action);
    assert_eq!("combo_selected", state.screen_state.last_event);
    assert_eq!("selected=two", state.screen_state.state_label);
}

#[test]
fn selection_list_control_buttons_apply_expected_actions_and_state_changes() {
    let mut state = state_for(SELECTION_LIST_PAGE);
    let rect = preview_detail::component_action_hit_rect(SELECTION_LIST_PAGE);
    let state_read = dedicated_dod_form_selection_list_live::selection_list_state_read_button_rect(
        rect.x, rect.y,
    );
    let select_row = dedicated_dod_form_selection_list_live::selection_list_select_row_button_rect(
        rect.x, rect.y,
    );
    let multi_toggle =
        dedicated_dod_form_selection_list_live::selection_list_multi_toggle_button_rect(
            rect.x, rect.y,
        );
    let keyboard_next =
        dedicated_dod_form_selection_list_live::selection_list_keyboard_next_button_rect(
            rect.x, rect.y,
        );
    let reset =
        dedicated_dod_form_selection_list_live::selection_list_reset_button_rect(rect.x, rect.y);

    assert!(apply_click(
        &mut state,
        state_read.x + CLICK_CENTER,
        state_read.y + CLICK_CENTER
    ));
    assert_eq!("selection_list_state_read", state.screen_state.last_action);
    assert_eq!(
        "single=none multi=none focus=none",
        state.screen_state.state_label
    );

    assert!(apply_click(
        &mut state,
        select_row.x + CLICK_CENTER,
        select_row.y + CLICK_CENTER
    ));
    assert_eq!("selection_list_select_row", state.screen_state.last_action);
    assert_eq!(
        "single=1 multi=none focus=1",
        state.screen_state.state_label
    );

    assert!(apply_click(
        &mut state,
        multi_toggle.x + CLICK_CENTER,
        multi_toggle.y + CLICK_CENTER
    ));
    assert_eq!(
        "selection_list_multi_toggle",
        state.screen_state.last_action
    );
    assert_eq!("single=1 multi=1 focus=1", state.screen_state.state_label);

    assert!(apply_click(
        &mut state,
        keyboard_next.x + CLICK_CENTER,
        keyboard_next.y + CLICK_CENTER
    ));
    assert_eq!(
        "selection_list_keyboard_next",
        state.screen_state.last_action
    );
    assert_eq!("single=2 multi=1 focus=2", state.screen_state.state_label);

    assert!(apply_click(
        &mut state,
        reset.x + CLICK_CENTER,
        reset.y + CLICK_CENTER
    ));
    assert_eq!("selection_list_reset", state.screen_state.last_action);
    assert_eq!(
        "single=none multi=none focus=none",
        state.screen_state.state_label
    );
}
