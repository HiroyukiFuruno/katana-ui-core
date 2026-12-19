use super::{
    CLICK_OFFSET, StorybookLiveInteractionScenario, component_body_pixel_diff, page_state,
    render_state, scenario,
};

use crate::visual::layout_metrics::LayoutRect;

use crate::visual::preview_detail;

use crate::visual::selection_control_metrics;

use crate::visual::window_interaction::{
    apply_clickable_keyboard_activation_for_audit, apply_hover_at, apply_select_scroll_for_audit,
    focus_clickable_at_for_audit,
};

const COMBO_BOX_PAGE: &str = "combo-box";

const SELECT_BOX_PAGE: &str = "select-box";

fn combo_box_focus_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(COMBO_BOX_PAGE);
    let before = render_state(COMBO_BOX_PAGE, &state);
    let field = combo_box_field();
    let focused =
        focus_clickable_at_for_audit(&mut state, field.x + CLICK_OFFSET, field.y + CLICK_OFFSET);
    let after = render_state(COMBO_BOX_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(COMBO_BOX_PAGE, &before, &after);
    let passed = focused
        && state.screen_state.last_action == "combo_focus"
        && state.screen_state.last_event == "combo_focused"
        && state.screen_state.state_label == "focus=true"
        && state.screen_state.is_button_focused()
        && body_pixel_diff > 0;
    scenario(
        COMBO_BOX_PAGE,
        "combo_box_focus",
        "focus",
        focused,
        passed,
        body_pixel_diff,
        &state,
    )
}

fn combo_box_keyboard_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(COMBO_BOX_PAGE);
    let field = combo_box_field();
    let focused =
        focus_clickable_at_for_audit(&mut state, field.x + CLICK_OFFSET, field.y + CLICK_OFFSET);
    let before = render_state(COMBO_BOX_PAGE, &state);
    let activated = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(COMBO_BOX_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(COMBO_BOX_PAGE, &before, &after);
    let passed = focused
        && activated
        && state.screen_state.last_action == "combo_keyboard_select"
        && state.screen_state.last_event == "combo_selected"
        && state.screen_state.state_label == "selected=two"
        && body_pixel_diff > 0;
    scenario(
        COMBO_BOX_PAGE,
        "combo_box_keyboard_select",
        "keyboard",
        activated,
        passed,
        body_pixel_diff,
        &state,
    )
}

#[path = "live_interaction_audit_text_controls/box_scenario_select.rs"]
mod box_scenario_select;
use box_scenario_select::combo_box_field;
pub(super) use box_scenario_select::scenarios;
