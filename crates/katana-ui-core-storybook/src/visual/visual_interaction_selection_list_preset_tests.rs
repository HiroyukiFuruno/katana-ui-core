use super::canvas::Canvas;
use super::dedicated_dod_form_selection_list_live;
use super::layout_metrics::LayoutRect;
use super::visual_interaction_test_support::component_body_pixel_diff;
use super::window_interaction::{StorybookWindowState, apply_click};
use super::{preview_detail, render};

const DIFF_THRESHOLD: usize = 80;
const PRIMARY_INSTANCE: &str = "selection.primary";
const SECONDARY_INSTANCE: &str = "selection.secondary";
const SELECTION_LIST_PAGE: &str = "selection-list";
const CLICK_INSET: usize = 2;
const SELECT_PRESET: usize = 1;
const MULTI_PRESET: usize = 2;
const DYNAMIC_ROW_INDEX: usize = 1;
const DYNAMIC_MULTI_MASK: u8 = 0b10;

#[test]
fn selection_list_window_interaction_keeps_instance_state_isolated_across_presets() {
    let mut state = state_for_selection_list();

    state.select_preset(SELECT_PRESET);
    state.select_instance(PRIMARY_INSTANCE);
    let (primary_select, primary_select_canvas) = select_primary_row(&mut state);

    let primary_multi = toggle_primary_multi(&mut state);

    state.select_instance(SECONDARY_INSTANCE);
    let secondary_select_canvas = assert_secondary_select_state(&mut state);

    state.select_instance(PRIMARY_INSTANCE);
    assert_primary_select_restored(&primary_select, &state);
    assert_primary_multi_restored(&primary_multi, &mut state);
    assert!(
        component_body_pixel_diff(
            SELECTION_LIST_PAGE,
            &primary_select_canvas,
            &secondary_select_canvas,
        ) > DIFF_THRESHOLD
    );
}

fn select_primary_row(
    state: &mut StorybookWindowState,
) -> (super::screen_state::StorybookScreenState, Canvas) {
    click_select_row(state);
    let selected = state.screen_state.clone();
    let canvas = render_state(state);
    assert_eq!(
        Some(DYNAMIC_ROW_INDEX),
        selected.selection.selection_list_selected_index
    );
    (selected, canvas)
}

fn toggle_primary_multi(
    state: &mut StorybookWindowState,
) -> super::screen_state::StorybookScreenState {
    state.select_preset(MULTI_PRESET);
    assert_eq!(
        None,
        state.screen_state.selection.selection_list_selected_index
    );
    click_multi_toggle(state);
    let selected = state.screen_state.clone();
    assert_eq!(
        DYNAMIC_MULTI_MASK,
        selected.selection.selection_list_multi_mask
    );
    selected
}

fn assert_secondary_select_state(state: &mut StorybookWindowState) -> Canvas {
    assert_eq!("none", state.screen_state.last_action);
    assert_eq!(0, state.screen_state.selection.selection_list_multi_mask);
    state.select_preset(SELECT_PRESET);
    assert_eq!(
        None,
        state.screen_state.selection.selection_list_selected_index
    );
    render_state(state)
}

fn assert_primary_select_restored(
    primary: &super::screen_state::StorybookScreenState,
    state: &StorybookWindowState,
) {
    assert_eq!(primary.last_action, state.screen_state.last_action);
    assert_eq!(
        primary.selection.selection_list_selected_index,
        state.screen_state.selection.selection_list_selected_index
    );
}

fn assert_primary_multi_restored(
    primary: &super::screen_state::StorybookScreenState,
    state: &mut StorybookWindowState,
) {
    state.select_preset(MULTI_PRESET);
    assert_eq!(primary.last_action, state.screen_state.last_action);
    assert_eq!(
        primary.selection.selection_list_multi_mask,
        state.screen_state.selection.selection_list_multi_mask
    );
}

fn click_select_row(state: &mut StorybookWindowState) {
    click_rect(
        state,
        dedicated_dod_form_selection_list_live::selection_list_select_row_button_rect(
            component().x,
            component().y,
        ),
    );
}

fn click_multi_toggle(state: &mut StorybookWindowState) {
    click_rect(
        state,
        dedicated_dod_form_selection_list_live::selection_list_multi_toggle_button_rect(
            component().x,
            component().y,
        ),
    );
}

fn click_rect(state: &mut StorybookWindowState, rect: LayoutRect) {
    assert!(apply_click(
        state,
        rect.x + CLICK_INSET,
        rect.y + CLICK_INSET,
    ));
}

fn component() -> LayoutRect {
    preview_detail::component_action_hit_rect(SELECTION_LIST_PAGE)
}

fn state_for_selection_list() -> StorybookWindowState {
    StorybookWindowState {
        selected_page: SELECTION_LIST_PAGE,
        ..StorybookWindowState::default()
    }
}

fn render_state(state: &StorybookWindowState) -> Canvas {
    render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    )
}
