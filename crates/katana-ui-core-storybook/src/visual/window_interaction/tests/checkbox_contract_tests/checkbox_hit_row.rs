use super::*;

#[test]
fn checkbox_hit_target_includes_mark_label_and_row() {
    let mut state = StorybookWindowState {
        selected_page: "checkbox",
        ..StorybookWindowState::default()
    };
    let row = dedicated_dod_form_binary_choice_live::checkbox_row_rect(0, HERO_X, HERO_Y);
    let mark = dedicated_dod_form_binary_choice_live::checkbox_mark_rect(0, HERO_X, HERO_Y);
    let label = dedicated_dod_form_binary_choice_live::checkbox_label_rect(0, HERO_X, HERO_Y);
    let action_rect = preview_detail::component_action_hit_rect("checkbox");

    for (index, point) in [
        (mark.x + CLICK_CENTER, mark.y + CLICK_CENTER),
        (label.x + CLICK_CENTER, label.y + CLICK_CENTER),
        (row.x + CLICK_CENTER, row.y + CLICK_CENTER),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            Some(StorybookButtonOperation::CheckboxToggle(0)),
            button_operation_at(&state, point.0, point.1)
        );
        assert_eq!(
            StorybookCursorStyle::PointingHand,
            cursor_style_at_for_test(&state, point.0, point.1)
        );
        assert!(action_rect.contains(point.0, point.1));
        assert!(apply_click(&mut state, point.0, point.1));
        assert_eq!(index + 1, state.screen_state.action_count);
    }
    assert_eq!(3, state.screen_state.action_count);
    assert_eq!("checkbox_toggle", state.screen_state.last_action);
    assert_eq!("checked_changed", state.screen_state.last_event);
    assert_eq!("before=false after=true", state.screen_state.state_label);
    assert!(state.screen_state.is_checkbox_checked());
}

#[test]
fn checkbox_rows_toggle_independently_and_can_both_be_checked() {
    let mut state = StorybookWindowState {
        selected_page: "checkbox",
        ..StorybookWindowState::default()
    };
    let first_row = dedicated_dod_form_binary_choice_live::checkbox_row_rect(0, HERO_X, HERO_Y);
    let second_row = dedicated_dod_form_binary_choice_live::checkbox_row_rect(1, HERO_X, HERO_Y);

    assert_eq!(
        Some(StorybookButtonOperation::CheckboxToggle(0)),
        button_operation_at(
            &state,
            first_row.x + CLICK_CENTER,
            first_row.y + CLICK_CENTER
        )
    );
    assert!(apply_click(
        &mut state,
        first_row.x + CLICK_CENTER,
        first_row.y + CLICK_CENTER
    ));
    let first_checked_canvas = render_checkbox(&state);
    assert!(state.screen_state.is_checkbox_checked_at(0));
    assert!(!state.screen_state.is_checkbox_checked_at(1));

    assert_eq!(
        Some(StorybookButtonOperation::CheckboxToggle(1)),
        button_operation_at(
            &state,
            second_row.x + CLICK_CENTER,
            second_row.y + CLICK_CENTER
        )
    );
    assert!(apply_click(
        &mut state,
        second_row.x + CLICK_CENTER,
        second_row.y + CLICK_CENTER
    ));
    let both_checked_canvas = render_checkbox(&state);
    let second_mark = dedicated_dod_form_binary_choice_live::checkbox_mark_rect(1, HERO_X, HERO_Y);
    assert!(state.screen_state.is_checkbox_checked_at(0));
    assert!(state.screen_state.is_checkbox_checked_at(1));
    assert!(state.screen_state.checkbox_state_snapshot_at(0).checked);
    assert!(state.screen_state.checkbox_state_snapshot_at(1).checked);
    assert_ne!(
        pixel_at(
            &first_checked_canvas,
            second_mark.x + CLICK_CENTER,
            second_mark.y + CLICK_CENTER
        ),
        pixel_at(
            &both_checked_canvas,
            second_mark.x + CLICK_CENTER,
            second_mark.y + CLICK_CENTER
        ),
        "second checkbox row must render its own checked mark"
    );
}

#[test]
fn checkbox_status_reflects_focused_secondary_row_state() {
    let mut state = StorybookWindowState {
        selected_page: "checkbox",
        ..StorybookWindowState::default()
    };
    let second_row = dedicated_dod_form_binary_choice_live::checkbox_row_rect(1, HERO_X, HERO_Y);
    let status = dedicated_dod_form_binary_choice_live::checkbox_state_row_rect(HERO_X, HERO_Y);

    assert!(apply_click(
        &mut state,
        second_row.x + CLICK_CENTER,
        second_row.y + CLICK_CENTER
    ));
    assert!(state.screen_state.is_checkbox_checked_at(1));
    assert!(!state.screen_state.is_checkbox_checked_at(0));

    let canvas = render_checkbox(&state);
    assert!(
        text_in_rect(&canvas, status).contains("checked=true"),
        "checkbox status row must report the focused secondary row state"
    );
}

#[test]
fn checkbox_hit_target_rect_stays_inside_preview_body() {
    let hit_rect = preview_detail::component_action_hit_rect("checkbox");
    let row = dedicated_dod_form_binary_choice_live::checkbox_row_rect(0, HERO_X, HERO_Y);
    let read =
        dedicated_dod_form_binary_choice_live::checkbox_state_read_button_rect(HERO_X, HERO_Y);
    let toggle = dedicated_dod_form_binary_choice_live::checkbox_toggle_button_rect(HERO_X, HERO_Y);
    let reset = dedicated_dod_form_binary_choice_live::checkbox_reset_button_rect(HERO_X, HERO_Y);

    assert!(hit_rect.inside_content());
    assert!(hit_rect.overlaps(row));
    assert!(hit_rect.overlaps(read));
    assert!(hit_rect.overlaps(toggle));
    assert!(hit_rect.overlaps(reset));
    assert!(!read.overlaps(toggle));
    assert!(!toggle.overlaps(reset));
    assert!(
        layout_metrics::button_setting_hit_rect().x > hit_rect.right(),
        "inspector setting row must not overlap checkbox preview body"
    );
}

pub(super) fn render_checkbox(state: &StorybookWindowState) -> Canvas {
    render::render_storybook_canvas_with_screen_state(
        "dark",
        "checkbox",
        state.preset_index,
        state.screen_state.clone(),
    )
}
