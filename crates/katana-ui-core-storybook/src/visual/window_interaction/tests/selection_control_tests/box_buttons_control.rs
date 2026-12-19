use super::*;

#[test]
fn search_box_hit_target_includes_field_clear_and_control_buttons() {
    let mut state = state_for(SEARCH_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(SEARCH_BOX_PAGE);
    let read = dedicated_dod_form_input_live::search_state_read_button_rect(rect.x, rect.y);
    let type_query = dedicated_dod_form_input_live::search_type_query_button_rect(rect.x, rect.y);
    let submit = dedicated_dod_form_input_live::search_submit_button_rect(rect.x, rect.y);
    let clear = dedicated_dod_form_input_live::search_clear_button_rect(rect.x, rect.y);
    let case_toggle = dedicated_dod_form_input_live::search_case_toggle_button_rect(rect.x, rect.y);
    let regex_toggle =
        dedicated_dod_form_input_live::search_regex_toggle_button_rect(rect.x, rect.y);

    let field = dedicated_dod_form_input_live::search_field_rect(rect.x, rect.y);
    let inline_clear = dedicated_dod_form_input_live::search_inline_clear_rect(rect.x, rect.y);
    assert!(rect.contains(SEARCH_CLEAR_X + rect.x, SEARCH_CLEAR_Y + rect.y));
    assert!(apply_click(
        &mut state,
        field.x + CLICK_CENTER,
        field.y + CLICK_CENTER
    ));
    assert_eq!("search_type_query", state.screen_state.last_action);
    assert!(apply_click(
        &mut state,
        inline_clear.x + CLICK_CENTER,
        inline_clear.y + CLICK_CENTER
    ));
    assert_eq!("search_clear", state.screen_state.last_action);
    assert!(apply_click(
        &mut state,
        read.x + CLICK_CENTER,
        read.y + CLICK_CENTER
    ));
    assert!(apply_click(
        &mut state,
        type_query.x + CLICK_CENTER,
        type_query.y + CLICK_CENTER
    ));
    assert!(apply_click(
        &mut state,
        submit.x + CLICK_CENTER,
        submit.y + CLICK_CENTER
    ));
    assert!(apply_click(
        &mut state,
        clear.x + CLICK_CENTER,
        clear.y + CLICK_CENTER
    ));
    assert!(apply_click(
        &mut state,
        case_toggle.x + CLICK_CENTER,
        case_toggle.y + CLICK_CENTER
    ));
    assert!(apply_click(
        &mut state,
        regex_toggle.x + CLICK_CENTER,
        regex_toggle.y + CLICK_CENTER
    ));
    assert_eq!("search_regex_toggle", state.screen_state.last_action);
}

#[test]
fn select_box_hit_target_includes_trigger_option_and_control_buttons() {
    let mut state = state_for(SELECT_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(SELECT_BOX_PAGE);
    let trigger = LayoutRect::new(
        rect.x + sc::TRIGGER_X,
        rect.y + sc::TRIGGER_Y,
        sc::TRIGGER_WIDTH,
        sc::TRIGGER_HEIGHT,
    );
    let option_label_x = rect.x + sc::TRIGGER_X + sc::TEXT_X;
    let option_label_y =
        rect.y + sc::SELECT_OPTIONS_Y + sc::SELECT_OPTION_HEIGHT * 2 + CLICK_CENTER;
    let read = dedicated_dod_form_select_live::select_state_read_button_rect(rect.x, rect.y);
    let open = dedicated_dod_form_select_live::select_open_button_rect(rect.x, rect.y);
    let close = dedicated_dod_form_select_live::select_close_button_rect(rect.x, rect.y);
    let reset = dedicated_dod_form_select_live::select_reset_button_rect(rect.x, rect.y);

    assert!(rect.contains(trigger.x + CLICK_CENTER, trigger.y + CLICK_CENTER));
    assert!(!read.overlaps(open));
    assert!(!open.overlaps(close));
    assert!(!close.overlaps(reset));

    assert!(apply_click(
        &mut state,
        read.x + CLICK_CENTER,
        read.y + CLICK_CENTER
    ));
    assert_eq!("select_state_read", state.screen_state.last_action);
    assert!(apply_click(
        &mut state,
        open.x + CLICK_CENTER,
        open.y + CLICK_CENTER
    ));
    assert_eq!("select_open", state.screen_state.last_action);
    assert!(apply_click(
        &mut state,
        close.x + CLICK_CENTER,
        close.y + CLICK_CENTER
    ));
    assert_eq!("select_close", state.screen_state.last_action);
    assert!(apply_click(
        &mut state,
        reset.x + CLICK_CENTER,
        reset.y + CLICK_CENTER
    ));
    assert_eq!("select_reset", state.screen_state.last_action);

    assert!(apply_click(
        &mut state,
        trigger.x + CLICK_CENTER,
        trigger.y + CLICK_CENTER
    ));
    assert!(apply_click(&mut state, option_label_x, option_label_y));
    assert_eq!("select_option", state.screen_state.last_action);
    assert_eq!("select_box_selected", state.screen_state.last_event);
    assert_eq!("selected=dark", state.screen_state.state_label);
}

#[test]
fn select_box_visual_state_matches_core_select_box_selected_contract() {
    let mut core_select = molecule::SelectBox::new("Select box")
        .item(molecule::ChoiceItem::new("light", "Light"))
        .item(molecule::ChoiceItem::new("dark", "Dark"))
        .item(molecule::ChoiceItem::new("system", "System"));
    let target = core_select.state_id().clone();
    let core_result = core_select.apply_action(&UiAction::select_box_selected(target, 1));
    assert!(
        core_result
            .callback_log
            .iter()
            .any(|it| it.action == "select_box_selected")
    );
    let core_node: katana_ui_core::render_model::UiNode = core_select.into();
    let core_interaction = &core_node.props().interaction;
    assert_eq!(1, core_interaction.selected_index);
    assert!(core_interaction.has_selection);
    assert_eq!("dark", core_interaction.value);
    assert!(!core_interaction.open);

    let mut visual = state_for(SELECT_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(SELECT_BOX_PAGE);
    assert!(apply_click(
        &mut visual,
        rect.x + sc::TRIGGER_X + CLICK_CENTER,
        rect.y + sc::TRIGGER_Y + CLICK_CENTER
    ));
    assert!(apply_click(
        &mut visual,
        rect.x + OPTION_X_OFFSET,
        rect.y + SELECT_DARK_OPTION_Y_OFFSET
    ));
    assert_eq!(Some(2), visual.screen_state.selection.select_selected_index);
    assert_eq!("selected=dark", visual.screen_state.state_label);
}
