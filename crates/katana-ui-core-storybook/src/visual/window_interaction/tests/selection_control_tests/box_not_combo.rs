use super::*;

#[test]
fn combo_box_surface_filters_then_selects_option() {
    let mut state = state_for(COMBO_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(COMBO_BOX_PAGE);
    let before = render_state(&state);

    assert!(apply_click(
        &mut state,
        rect.x + TRIGGER_X_OFFSET,
        rect.y + TRIGGER_Y_OFFSET
    ));
    assert_eq!("combo_filter", state.screen_state.last_action);
    assert_eq!("combo_filtered", state.screen_state.last_event);
    assert_eq!("query=tw", state.screen_state.state_label);
    let filtered = render_state(&state);
    assert!(
        component_body_pixel_diff(COMBO_BOX_PAGE, &before, &filtered)
            > COMPONENT_BODY_DIFF_THRESHOLD
    );

    assert!(apply_click(
        &mut state,
        rect.x + OPTION_X_OFFSET,
        rect.y + COMBO_TWO_OPTION_Y_OFFSET
    ));
    assert_eq!("combo_select", state.screen_state.last_action);
    assert_eq!("combo_selected", state.screen_state.last_event);
    assert_eq!("selected=two", state.screen_state.state_label);
    assert!(
        component_body_pixel_diff(COMBO_BOX_PAGE, &filtered, &render_state(&state))
            > COMPONENT_BODY_DIFF_THRESHOLD
    );
}

#[test]
fn combo_box_filtered_option_region_is_not_clickable_when_closed() {
    let mut state = state_for(COMBO_BOX_PAGE);
    let rect = preview_detail::component_action_hit_rect(COMBO_BOX_PAGE);

    assert_eq!(None, state.screen_state.selection.combo_selected_index);
    assert!(apply_click(
        &mut state,
        rect.x + OPTION_X_OFFSET,
        rect.y + COMBO_TWO_OPTION_Y_OFFSET
    ));
    assert_eq!(None, state.screen_state.selection.combo_selected_index);
}

#[test]
fn search_box_layout_parts_do_not_overlap_on_base_state() {
    let rect = preview_detail::component_action_hit_rect(SEARCH_BOX_PAGE);

    let field = LayoutRect::new(
        rect.x + SEARCH_FIELD_X,
        rect.y + SEARCH_FIELD_Y,
        SEARCH_FIELD_WIDTH,
        SEARCH_FIELD_HEIGHT,
    );
    let clear = LayoutRect::new(
        rect.x + SEARCH_CLEAR_X,
        rect.y + SEARCH_CLEAR_Y,
        SEARCH_CLEAR_SIZE,
        SEARCH_CLEAR_SIZE,
    );
    let status = LayoutRect::new(
        rect.x + SEARCH_STATUS_X,
        rect.y + SEARCH_STATUS_Y,
        SEARCH_STATUS_WIDTH,
        SEARCH_STATUS_HEIGHT,
    );
    let status_row_span = SEARCH_STATUS_HEIGHT + SEARCH_STATUS_GAP;
    let read = dedicated_dod_form_input_live::search_state_read_button_rect(rect.x, rect.y);
    let type_query = dedicated_dod_form_input_live::search_type_query_button_rect(rect.x, rect.y);
    let submit = dedicated_dod_form_input_live::search_submit_button_rect(rect.x, rect.y);
    let clear_button = dedicated_dod_form_input_live::search_clear_button_rect(rect.x, rect.y);
    let case_toggle = dedicated_dod_form_input_live::search_case_toggle_button_rect(rect.x, rect.y);
    let regex_toggle =
        dedicated_dod_form_input_live::search_regex_toggle_button_rect(rect.x, rect.y);

    assert!(field.contains(clear.x, clear.y));
    assert!(field.contains(clear.right() - 1, clear.bottom() - 1));
    assert!(!field.overlaps(status));
    assert!(!status.overlaps(read));
    assert!(!read.overlaps(type_query));
    assert!(!submit.overlaps(clear_button));
    assert!(!case_toggle.overlaps(regex_toggle));
    let mut prev_row: Option<LayoutRect> = None;
    for row in 0..SEARCH_STATUS_ROW_COUNT {
        let row_rect = LayoutRect::new(
            status.x,
            status.y + row * status_row_span,
            status.width,
            status.height,
        );
        assert_eq!(status.x, row_rect.x);
        assert_eq!(status.width, row_rect.width);
        assert!(row_rect.x >= status.x);
        assert!(row_rect.right() <= status.right());
        if let Some(previous_row) = prev_row {
            assert_eq!(row_rect.y, previous_row.bottom() + SEARCH_STATUS_GAP);
            assert!(!row_rect.overlaps(previous_row));
        }
        assert!(!field.overlaps(row_rect));
        prev_row = Some(row_rect);
    }
}

#[test]
fn select_box_layout_parts_do_not_overlap_in_open_and_base_states() {
    let rect = preview_detail::component_action_hit_rect(SELECT_BOX_PAGE);

    let trigger = LayoutRect::new(
        rect.x + sc::TRIGGER_X,
        rect.y + sc::TRIGGER_Y,
        sc::TRIGGER_WIDTH,
        sc::TRIGGER_HEIGHT,
    );
    let status = LayoutRect::new(
        rect.x + sc::STATUS_X,
        rect.y + sc::STATUS_Y,
        sc::STATUS_WIDTH,
        sc::STATUS_HEIGHT,
    );
    assert!(!trigger.overlaps(status));

    let mut state = state_for(SELECT_BOX_PAGE);
    let opened_rect = {
        let _ = apply_click(
            &mut state,
            rect.x + sc::TRIGGER_X + 1,
            rect.y + sc::TRIGGER_Y + 1,
        );
        LayoutRect::new(
            rect.x + sc::TRIGGER_X,
            rect.y + sc::SELECT_OPTIONS_Y,
            sc::TRIGGER_WIDTH,
            sc::SELECT_OPTION_HEIGHT * sc::SELECT_OPTION_COUNT,
        )
    };
    assert!(!opened_rect.overlaps(status));
}
