use super::*;

#[test]
fn checkbox_checked_preset_does_not_keep_mark_after_state_turns_false() {
    let mut state = StorybookWindowState {
        selected_page: "checkbox",
        ..StorybookWindowState::default()
    };
    state.select_preset(CHECKBOX_CHECKED_PRESET_INDEX);
    let first_row = dedicated_dod_form_binary_choice_live::checkbox_row_rect(0, HERO_X, HERO_Y);
    let first_mark = dedicated_dod_form_binary_choice_live::checkbox_mark_rect(0, HERO_X, HERO_Y);
    let initial_canvas = render_checkbox(&state);

    assert!(state.screen_state.is_checkbox_checked_at(0));
    assert!(count_color_in_rect(&initial_canvas, first_mark, CHECKBOX_ACCENT) > 0);
    assert!(apply_click(
        &mut state,
        first_row.x + CLICK_CENTER,
        first_row.y + CLICK_CENTER
    ));
    assert_eq!("before=true after=false", state.screen_state.state_label);
    assert!(!state.screen_state.is_checkbox_checked_at(0));

    let canvas = render_checkbox(&state);
    assert_eq!(0, count_color_in_rect(&canvas, first_mark, CHECKBOX_ACCENT));
    assert_eq!(0, count_color_in_rect(&canvas, first_mark, CHECKBOX_GLYPH));
}

#[test]
fn checkbox_state_read_and_toggle_keep_core_state_id_and_checked_in_sync() {
    let mut state = StorybookWindowState {
        selected_page: "checkbox",
        ..StorybookWindowState::default()
    };
    let read =
        dedicated_dod_form_binary_choice_live::checkbox_state_read_button_rect(HERO_X, HERO_Y);
    let toggle = dedicated_dod_form_binary_choice_live::checkbox_toggle_button_rect(HERO_X, HERO_Y);
    let reset = dedicated_dod_form_binary_choice_live::checkbox_reset_button_rect(HERO_X, HERO_Y);
    let initial_state_id = state
        .screen_state
        .checkbox_state_snapshot()
        .state_id
        .clone();

    assert!(apply_click(
        &mut state,
        read.x + CLICK_CENTER,
        read.y + CLICK_CENTER
    ));
    assert_eq!(
        initial_state_id,
        state.screen_state.checkbox_state_snapshot().state_id
    );
    assert!(!state.screen_state.checkbox_state_snapshot().checked);

    assert!(apply_click(
        &mut state,
        toggle.x + CLICK_CENTER,
        toggle.y + CLICK_CENTER
    ));
    assert_eq!(
        initial_state_id,
        state.screen_state.checkbox_state_snapshot().state_id
    );
    assert!(state.screen_state.checkbox_state_snapshot().checked);
    assert_eq!("before=false after=true", state.screen_state.state_label);

    assert!(apply_click(
        &mut state,
        reset.x + CLICK_CENTER,
        reset.y + CLICK_CENTER
    ));
    assert_eq!(
        initial_state_id,
        state.screen_state.checkbox_state_snapshot().state_id
    );
    assert!(!state.screen_state.checkbox_state_snapshot().checked);
    assert_eq!("before=true after=false", state.screen_state.state_label);
}

#[test]
fn checkbox_row_toggle_matches_core_public_checkbox_action_snapshot() {
    let mut storybook_state = StorybookWindowState {
        selected_page: "checkbox",
        ..StorybookWindowState::default()
    };
    let first_row = dedicated_dod_form_binary_choice_live::checkbox_row_rect(0, HERO_X, HERO_Y);
    let before = storybook_state
        .screen_state
        .checkbox_state_snapshot()
        .clone();
    let mut core_checkbox = Checkbox::new("Storybook Checkbox").set_state(before.clone());
    let _result =
        core_checkbox.apply_action(&UiAction::checkbox_checked(before.state_id.clone(), true));
    let expected = core_checkbox.state_snapshot();

    assert!(apply_click(
        &mut storybook_state,
        first_row.x + CLICK_CENTER,
        first_row.y + CLICK_CENTER
    ));
    let actual = storybook_state.screen_state.checkbox_state_snapshot();

    assert_eq!(expected.state_id, actual.state_id);
    assert_eq!(expected.checked, actual.checked);
    assert_eq!(
        expected.interaction.has_selection,
        actual.interaction.has_selection
    );
    assert_eq!(
        expected.interaction.selected_index,
        actual.interaction.selected_index
    );
}

pub(super) fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> Option<u32> {
    if x >= canvas.width() || y >= canvas.height() {
        return None;
    }
    Some(canvas.pixels()[y * canvas.width() + x])
}

pub(super) fn count_color_in_rect(
    canvas: &Canvas,
    rect: layout_metrics::LayoutRect,
    color: u32,
) -> usize {
    (rect.y..rect.bottom())
        .flat_map(|y| (rect.x..rect.right()).map(move |x| (x, y)))
        .filter(|(x, y)| pixel_at(canvas, *x, *y) == Some(color))
        .count()
}

pub(super) fn text_in_rect(canvas: &Canvas, rect: layout_metrics::LayoutRect) -> String {
    canvas
        .text_runs()
        .iter()
        .filter(|run| rect.overlaps(run.rect()))
        .map(|run| run.text())
        .collect::<Vec<_>>()
        .join(" ")
}
