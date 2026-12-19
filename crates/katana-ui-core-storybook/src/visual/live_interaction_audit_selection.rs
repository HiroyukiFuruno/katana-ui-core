use super::{
    CLICK_OFFSET, StorybookLiveInteractionScenario, component_body_pixel_diff, page_state,
    render_state, scenario,
};

use crate::visual::preview_detail;

use crate::visual::selection_screen_state::SelectionScreenAction;

use crate::visual::window_interaction::{
    apply_clickable_keyboard_activation_for_audit, apply_hover_at, apply_select_scroll_for_audit,
    focus_clickable_at_for_audit,
};

const SELECT_BOX_PAGE: &str = "select-box";

const SELECTION_LIST_PAGE: &str = "selection-list";

fn select_keyboard_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(SELECT_BOX_PAGE);
    let target = preview_detail::component_action_hit_rect(SELECT_BOX_PAGE);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before = render_state(SELECT_BOX_PAGE, &state);
    let activated = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(SELECT_BOX_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(SELECT_BOX_PAGE, &before, &after);
    let passed = focused
        && activated
        && state.screen_state.last_action == "select_keyboard_select"
        && state.screen_state.last_event == "select_box_selected"
        && state.screen_state.state_label == "selected=light"
        && state.screen_state.selection.select_selected_index == Some(1)
        && body_pixel_diff > 0;
    scenario(
        SELECT_BOX_PAGE,
        "select_keyboard_select",
        "keyboard",
        activated,
        passed,
        body_pixel_diff,
        &state,
    )
}

fn select_scroll_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(SELECT_BOX_PAGE);
    let before = render_state(SELECT_BOX_PAGE, &state);
    let target = preview_detail::component_action_hit_rect(SELECT_BOX_PAGE);
    let scrolled =
        apply_select_scroll_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(SELECT_BOX_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(SELECT_BOX_PAGE, &before, &after);
    let passed = scrolled
        && state.screen_state.last_action == "select_option_scroll"
        && state.screen_state.last_event == "select_options_scrolled"
        && state.screen_state.state_label == "scroll=1"
        && state.screen_state.selection.select_open
        && state.screen_state.selection.select_scroll_offset == 1
        && body_pixel_diff > 0;
    scenario(
        SELECT_BOX_PAGE,
        "select_option_scroll",
        "scroll",
        scrolled,
        passed,
        body_pixel_diff,
        &state,
    )
}

#[path = "live_interaction_audit_selection/scenario_list_selection.rs"]
mod scenario_list_selection;
pub(super) use scenario_list_selection::scenarios;
