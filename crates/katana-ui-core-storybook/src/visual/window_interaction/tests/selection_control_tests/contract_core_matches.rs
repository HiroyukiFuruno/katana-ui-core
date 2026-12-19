use super::*;

#[test]
fn search_box_visual_state_matches_core_search_box_state_contract() {
    let mut core_search = molecule::SearchBox::new("Search box")
        .value("query")
        .submit_on_enter(true);
    let target = core_search.state_id().clone();
    let _ = core_search.apply_action(&UiAction::input_value(target.clone(), "typed query"));
    let _ = core_search.apply_action(&UiAction::cursor_selection(target.clone(), 11, 0, 11));
    let core_result = core_search.apply_action(&UiAction::search_submitted(target.clone()));
    assert!(
        core_result
            .callback_log
            .iter()
            .any(|it| it.action == "search_submitted")
    );
    let _ = core_search.apply_action(&UiAction::clear_value(target));
    let core_node: katana_ui_core::render_model::UiNode = core_search.into();
    let core_interaction = &core_node.props().interaction;
    assert_eq!("", core_interaction.value);
    assert_eq!(11, core_interaction.cursor);
    assert_eq!(0, core_interaction.selection_start);
    assert_eq!(11, core_interaction.selection_end);

    let mut visual = state_for(SEARCH_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(SEARCH_BOX_PAGE);
    for point in [
        dedicated_dod_form_input_live::search_type_query_button_rect(rect.x, rect.y),
        dedicated_dod_form_input_live::search_submit_button_rect(rect.x, rect.y),
        dedicated_dod_form_input_live::search_clear_button_rect(rect.x, rect.y),
    ] {
        assert!(apply_click(
            &mut visual,
            point.x + CLICK_CENTER,
            point.y + CLICK_CENTER
        ));
    }
    assert_eq!("search_clear", visual.screen_state.last_action);
    assert_eq!(
        "value=empty case=false regex=false",
        visual.screen_state.state_label
    );
    assert!(!visual.screen_state.search_box.typed);
    assert!(visual.screen_state.search_box.cleared);
    assert!(!visual.screen_state.search_box.submitted);
    assert!(!visual.screen_state.search_box.case_sensitive);
    assert!(!visual.screen_state.search_box.regex);
}

#[test]
fn combo_box_visual_state_matches_core_combo_box_selected_contract() {
    let mut core_combo = molecule::ComboBox::new("Combo box")
        .item(molecule::ChoiceItem::new("one", "One"))
        .item(molecule::ChoiceItem::new("two", "Two"));
    let target = core_combo.state_id().clone();
    let core_result = core_combo.apply_action(&UiAction::select_box_selected(target, 1));
    assert!(
        core_result
            .callback_log
            .iter()
            .any(|it| it.action == "select_box_selected")
    );
    let core_node: katana_ui_core::render_model::UiNode = core_combo.into();
    let core_interaction = &core_node.props().interaction;
    assert_eq!(1, core_interaction.selected_index);
    assert!(core_interaction.has_selection);
    assert_eq!("two", core_interaction.value);
    assert!(!core_interaction.open);

    let mut visual = state_for(COMBO_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(COMBO_BOX_PAGE);
    assert!(apply_click(
        &mut visual,
        rect.x + sc::TRIGGER_X + CLICK_CENTER,
        rect.y + sc::TRIGGER_Y + CLICK_CENTER
    ));
    assert!(apply_click(
        &mut visual,
        rect.x + OPTION_X_OFFSET,
        rect.y + COMBO_TWO_OPTION_Y_OFFSET
    ));
    assert_eq!(Some(1), visual.screen_state.selection.combo_selected_index);
    assert_eq!("selected=two", visual.screen_state.state_label);
}

#[test]
fn selection_list_visual_state_matches_core_selection_list_state_contract() {
    let mut core_list = molecule::SelectionList::new("Selection list")
        .item(molecule::ChoiceItem::new("first", "First"))
        .item(molecule::ChoiceItem::new("second", "Second"))
        .item(molecule::ChoiceItem::new("third", "Third"));
    let target = core_list.state_id().clone();
    let selected = core_list.apply_action(&UiAction::select_box_selected(target.clone(), 1));
    let moved = core_list.apply_action(&UiAction::set_selected_index(target, 2));
    assert!(
        selected
            .callback_log
            .iter()
            .any(|it| it.action == "select_box_selected")
    );
    assert!(
        moved
            .callback_log
            .iter()
            .any(|it| it.action == "set_selected_index")
    );
    let core_node: katana_ui_core::render_model::UiNode = core_list.into();
    let core_interaction = &core_node.props().interaction;
    assert_eq!(2, core_interaction.selected_index);
    assert!(core_interaction.has_selection);
    assert_eq!("third", core_interaction.value);
    assert!(!core_interaction.open);

    let mut visual = state_for(SELECTION_LIST_PAGE);
    let rect = preview_detail::component_action_hit_rect(SELECTION_LIST_PAGE);
    for point in [
        dedicated_dod_form_selection_list_live::selection_list_select_row_button_rect(
            rect.x, rect.y,
        ),
        dedicated_dod_form_selection_list_live::selection_list_keyboard_next_button_rect(
            rect.x, rect.y,
        ),
    ] {
        assert!(apply_click(
            &mut visual,
            point.x + CLICK_CENTER,
            point.y + CLICK_CENTER
        ));
    }
    assert_eq!(
        "selection_list_keyboard_next",
        visual.screen_state.last_action
    );
    assert_eq!(
        "single=2 multi=none focus=2",
        visual.screen_state.state_label
    );
}
