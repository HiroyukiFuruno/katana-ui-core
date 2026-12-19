use super::*;

#[test]
fn selection_list_rows_and_status_do_not_overlap() {
    let rect = preview_detail::component_action_hit_rect(SELECTION_LIST_PAGE);
    let status = LayoutRect::new(
        rect.x + sc::STATUS_X,
        rect.y + sc::STATUS_Y,
        sc::STATUS_WIDTH,
        sc::STATUS_HEIGHT,
    );

    let rows_height = sc::SELECTION_LIST_ROW_HEIGHT * sc::SELECTION_LIST_ROW_COUNT;
    let rows = LayoutRect::new(
        rect.x + sc::TRIGGER_X,
        rect.y + sc::SELECTION_LIST_Y,
        sc::TRIGGER_WIDTH,
        rows_height,
    );
    assert!(!rows.overlaps(status));
    for index in 0..sc::SELECTION_LIST_ROW_COUNT {
        let row = LayoutRect::new(
            rows.x,
            rows.y + index * sc::SELECTION_LIST_ROW_HEIGHT,
            rows.width,
            sc::SELECTION_LIST_ROW_HEIGHT,
        );
        assert!(rows.overlaps(row));
        assert!(rows.contains(row.x, row.y));
        assert!(rows.contains(row.right() - 1, row.bottom() - 1));
    }
}

#[test]
fn selection_list_visual_and_catalog_use_same_typed_action_names() -> Result<(), String> {
    let list = StoryCatalog
        .examples()
        .into_iter()
        .find(|it| it.page == SELECTION_LIST_PAGE)
        .ok_or_else(|| "selection-list story missing".to_string())?;
    let catalog_actions: BTreeSet<String> = list
        .callback_logs
        .iter()
        .map(|it| it.action.clone())
        .filter(|it| {
            matches!(
                it.as_str(),
                "selection_list_state_read"
                    | "selection_list_select_row"
                    | "selection_list_multi_toggle"
                    | "selection_list_keyboard_next"
                    | "selection_list_reset"
            )
        })
        .collect();

    let mut state = state_for(SELECTION_LIST_PAGE);
    let rect = preview_detail::component_action_hit_rect(SELECTION_LIST_PAGE);
    let mut visual_actions: BTreeSet<String> = BTreeSet::new();
    for point in [
        dedicated_dod_form_selection_list_live::selection_list_state_read_button_rect(
            rect.x, rect.y,
        ),
        dedicated_dod_form_selection_list_live::selection_list_select_row_button_rect(
            rect.x, rect.y,
        ),
        dedicated_dod_form_selection_list_live::selection_list_multi_toggle_button_rect(
            rect.x, rect.y,
        ),
        dedicated_dod_form_selection_list_live::selection_list_keyboard_next_button_rect(
            rect.x, rect.y,
        ),
        dedicated_dod_form_selection_list_live::selection_list_reset_button_rect(rect.x, rect.y),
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
