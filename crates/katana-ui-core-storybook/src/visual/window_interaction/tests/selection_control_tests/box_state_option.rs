use super::*;

#[test]
fn select_box_surface_opens_then_selects_option() {
    let mut state = state_for(SELECT_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(SELECT_BOX_PAGE);
    let before = render_state(&state);

    assert!(apply_click(
        &mut state,
        rect.x + TRIGGER_X_OFFSET,
        rect.y + TRIGGER_Y_OFFSET
    ));
    assert_eq!("select_open", state.screen_state.last_action);
    assert_eq!("open", state.screen_state.last_event);
    assert_eq!("open=true", state.screen_state.state_label);
    let opened = render_state(&state);
    assert!(
        component_body_pixel_diff(SELECT_BOX_PAGE, &before, &opened)
            > COMPONENT_BODY_DIFF_THRESHOLD
    );

    assert!(apply_click(
        &mut state,
        rect.x + OPTION_X_OFFSET,
        rect.y + SELECT_DARK_OPTION_Y_OFFSET
    ));
    assert_eq!("select_option", state.screen_state.last_action);
    assert_eq!("select_box_selected", state.screen_state.last_event);
    assert_eq!("selected=dark", state.screen_state.state_label);
    assert!(
        component_body_pixel_diff(SELECT_BOX_PAGE, &opened, &render_state(&state))
            > COMPONENT_BODY_DIFF_THRESHOLD
    );
}

#[test]
fn select_box_option_click_without_opening_is_ignored() {
    let mut state = state_for(SELECT_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(SELECT_BOX_PAGE);

    assert_eq!(None, state.screen_state.selection.select_selected_index);
    assert!(apply_click(
        &mut state,
        rect.x + OPTION_X_OFFSET,
        rect.y + SELECT_DARK_OPTION_Y_OFFSET
    ));
    assert_eq!(None, state.screen_state.selection.select_selected_index);
}

#[test]
fn search_box_control_buttons_apply_expected_actions_and_state_changes() {
    let mut state = state_for(SEARCH_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(SEARCH_BOX_PAGE);
    let read = dedicated_dod_form_input_live::search_state_read_button_rect(rect.x, rect.y);
    let type_query = dedicated_dod_form_input_live::search_type_query_button_rect(rect.x, rect.y);
    let submit = dedicated_dod_form_input_live::search_submit_button_rect(rect.x, rect.y);
    let clear = dedicated_dod_form_input_live::search_clear_button_rect(rect.x, rect.y);
    let case_toggle = dedicated_dod_form_input_live::search_case_toggle_button_rect(rect.x, rect.y);
    let regex_toggle =
        dedicated_dod_form_input_live::search_regex_toggle_button_rect(rect.x, rect.y);

    assert!(apply_click(
        &mut state,
        read.x + CLICK_CENTER,
        read.y + CLICK_CENTER
    ));
    assert_eq!("search_state_read", state.screen_state.last_action);
    assert_eq!("search_value_read", state.screen_state.last_event);
    assert_eq!(
        "value=query case=false regex=false",
        state.screen_state.state_label
    );

    assert!(apply_click(
        &mut state,
        type_query.x + CLICK_CENTER,
        type_query.y + CLICK_CENTER
    ));
    assert_eq!("search_type_query", state.screen_state.last_action);
    assert_eq!("input_value", state.screen_state.last_event);
    assert_eq!(
        "value=typed query case=false regex=false",
        state.screen_state.state_label
    );
    assert!(state.screen_state.search_box.typed);
    assert!(!state.screen_state.search_box.cleared);
    assert!(!state.screen_state.search_box.submitted);

    assert!(apply_click(
        &mut state,
        submit.x + CLICK_CENTER,
        submit.y + CLICK_CENTER
    ));
    assert_eq!("search_submit", state.screen_state.last_action);
    assert_eq!("search_submitted", state.screen_state.last_event);
    assert_eq!(
        "value=typed query submitted=true",
        state.screen_state.state_label
    );
    assert!(state.screen_state.search_box.typed);
    assert!(state.screen_state.search_box.submitted);

    assert!(apply_click(
        &mut state,
        clear.x + CLICK_CENTER,
        clear.y + CLICK_CENTER
    ));
    assert_eq!("search_clear", state.screen_state.last_action);
    assert_eq!("clear_value", state.screen_state.last_event);
    assert_eq!(
        "value=empty case=false regex=false",
        state.screen_state.state_label
    );
    assert!(state.screen_state.search_box.cleared);
    assert!(!state.screen_state.search_box.typed);
    assert!(!state.screen_state.search_box.submitted);

    assert!(apply_click(
        &mut state,
        case_toggle.x + CLICK_CENTER,
        case_toggle.y + CLICK_CENTER
    ));
    assert_eq!("search_case_toggle", state.screen_state.last_action);
    assert_eq!("search_option_changed", state.screen_state.last_event);
    assert_eq!(
        "value=empty case=true regex=false",
        state.screen_state.state_label
    );

    assert!(apply_click(
        &mut state,
        regex_toggle.x + CLICK_CENTER,
        regex_toggle.y + CLICK_CENTER
    ));
    assert_eq!("search_regex_toggle", state.screen_state.last_action);
    assert_eq!("search_option_changed", state.screen_state.last_event);
    assert_eq!(
        "value=empty case=true regex=true",
        state.screen_state.state_label
    );
}

pub(super) fn state_for(page: &'static str) -> StorybookWindowState {
    StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    }
}

pub(super) fn render_state(state: &StorybookWindowState) -> crate::visual::Canvas {
    render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    )
}
