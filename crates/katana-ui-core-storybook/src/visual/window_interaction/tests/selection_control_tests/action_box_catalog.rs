use super::*;

#[test]
fn search_box_visual_and_catalog_use_same_typed_action_names() -> Result<(), String> {
    let search = StoryCatalog
        .examples()
        .into_iter()
        .find(|it| it.page == SEARCH_BOX_PAGE)
        .ok_or_else(|| "search-box story missing".to_string())?;
    let catalog_actions: BTreeSet<String> = search
        .callback_logs
        .iter()
        .map(|it| it.action.clone())
        .filter(|it| {
            matches!(
                it.as_str(),
                "search_state_read"
                    | "search_type_query"
                    | "search_submit"
                    | "search_clear"
                    | "search_case_toggle"
                    | "search_regex_toggle"
            )
        })
        .collect();

    let mut state = state_for(SEARCH_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(SEARCH_BOX_PAGE);
    let mut visual_actions: BTreeSet<String> = BTreeSet::new();
    for point in [
        dedicated_dod_form_input_live::search_state_read_button_rect(rect.x, rect.y),
        dedicated_dod_form_input_live::search_type_query_button_rect(rect.x, rect.y),
        dedicated_dod_form_input_live::search_submit_button_rect(rect.x, rect.y),
        dedicated_dod_form_input_live::search_clear_button_rect(rect.x, rect.y),
        dedicated_dod_form_input_live::search_case_toggle_button_rect(rect.x, rect.y),
        dedicated_dod_form_input_live::search_regex_toggle_button_rect(rect.x, rect.y),
    ] {
        assert!(apply_click(
            &mut state,
            point.x + CLICK_CENTER,
            point.y + CLICK_CENTER
        ));
        visual_actions.insert(state.screen_state.last_action.to_string());
    }

    assert_eq!(catalog_actions, visual_actions);
    Ok(())
}

#[test]
fn select_box_visual_and_catalog_use_same_typed_action_names() -> Result<(), String> {
    let select = StoryCatalog
        .examples()
        .into_iter()
        .find(|it| it.page == "select-box")
        .ok_or_else(|| "select-box story missing".to_string())?;
    let catalog_actions: BTreeSet<String> = select
        .callback_logs
        .iter()
        .map(|it| it.action.clone())
        .filter(|it| {
            matches!(
                it.as_str(),
                "select_state_read"
                    | "select_open"
                    | "select_close"
                    | "select_option"
                    | "select_reset"
            )
        })
        .collect();

    let mut state = state_for(SELECT_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(SELECT_BOX_PAGE);
    let read = dedicated_dod_form_select_live::select_state_read_button_rect(rect.x, rect.y);
    let open = dedicated_dod_form_select_live::select_open_button_rect(rect.x, rect.y);
    let close = dedicated_dod_form_select_live::select_close_button_rect(rect.x, rect.y);
    let reset = dedicated_dod_form_select_live::select_reset_button_rect(rect.x, rect.y);
    let mut visual_actions: BTreeSet<String> = BTreeSet::new();
    for point in [
        (read.x + CLICK_CENTER, read.y + CLICK_CENTER),
        (open.x + CLICK_CENTER, open.y + CLICK_CENTER),
        (close.x + CLICK_CENTER, close.y + CLICK_CENTER),
        (open.x + CLICK_CENTER, open.y + CLICK_CENTER),
        (
            rect.x + OPTION_X_OFFSET,
            rect.y + SELECT_DARK_OPTION_Y_OFFSET,
        ),
        (reset.x + CLICK_CENTER, reset.y + CLICK_CENTER),
    ] {
        assert!(apply_click(&mut state, point.0, point.1));
        visual_actions.insert(state.screen_state.last_action.to_string());
    }

    assert_eq!(catalog_actions, visual_actions);
    Ok(())
}

#[test]
fn combo_box_visual_and_catalog_use_same_typed_action_names() -> Result<(), String> {
    let combo = StoryCatalog
        .examples()
        .into_iter()
        .find(|it| it.page == "combo-box")
        .ok_or_else(|| "combo-box story missing".to_string())?;
    let catalog_actions: BTreeSet<String> = combo
        .callback_logs
        .iter()
        .map(|it| it.action.clone())
        .filter(|it| {
            matches!(
                it.as_str(),
                "combo_state_read" | "combo_filter" | "combo_select" | "combo_reset"
            )
        })
        .collect();

    let mut state = state_for(COMBO_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(COMBO_BOX_PAGE);
    let read = dedicated_dod_form_combo_live::combo_state_read_button_rect(rect.x, rect.y);
    let filter = dedicated_dod_form_combo_live::combo_filter_button_rect(rect.x, rect.y);
    let select = dedicated_dod_form_combo_live::combo_select_button_rect(rect.x, rect.y);
    let reset = dedicated_dod_form_combo_live::combo_reset_button_rect(rect.x, rect.y);
    let mut visual_actions: BTreeSet<String> = BTreeSet::new();
    for point in [
        (read.x + CLICK_CENTER, read.y + CLICK_CENTER),
        (filter.x + CLICK_CENTER, filter.y + CLICK_CENTER),
        (select.x + CLICK_CENTER, select.y + CLICK_CENTER),
        (reset.x + CLICK_CENTER, reset.y + CLICK_CENTER),
    ] {
        assert!(apply_click(&mut state, point.0, point.1));
        visual_actions.insert(state.screen_state.last_action.to_string());
    }

    assert_eq!(catalog_actions, visual_actions);
    Ok(())
}
