use super::{
    CLICK_OFFSET, PANEL_PAGE, ROW_PAGE, StorybookLiveInteractionScenario,
    apply_clickable_keyboard_activation_for_audit, apply_hover_at, apply_panel_resize_for_audit,
    apply_row_resize_for_audit, component_body_pixel_diff, focus_clickable_at_for_audit,
    page_state, render_state, scenario,
};

pub(super) fn row_keyboard_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(ROW_PAGE);
    let target = crate::visual::preview_detail::component_action_hit_rect(ROW_PAGE);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before = render_state(ROW_PAGE, &state);
    let activated = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(ROW_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(ROW_PAGE, &before, &after);
    let passed = focused
        && activated
        && state.screen_state.last_action == "row_keyboard_align"
        && state.screen_state.last_event == "layout_changed"
        && state.screen_state.state_label == "keyboard=align-center"
        && body_pixel_diff > 0;
    scenario(
        ROW_PAGE,
        "row_keyboard_align",
        "keyboard",
        activated,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn row_resize_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(ROW_PAGE);
    let before = render_state(ROW_PAGE, &state);
    let target = crate::visual::preview_detail::component_action_hit_rect(ROW_PAGE);
    let resized =
        apply_row_resize_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(ROW_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(ROW_PAGE, &before, &after);
    let passed = resized
        && state.screen_state.last_action == "row_resize"
        && state.screen_state.last_event == "layout_resized"
        && state.screen_state.state_label == "resize=row"
        && state.screen_state.live.layout.resized()
        && body_pixel_diff > 0;
    scenario(
        ROW_PAGE,
        "row_resize",
        "resize",
        resized,
        passed,
        body_pixel_diff,
        &state,
    )
}

#[path = "live_interaction_audit_toolbar_layout_panel_row/scenario_panel_hover.rs"]
mod scenario_panel_hover;
pub(super) use scenario_panel_hover::{
    panel_focus_scenario, panel_hover_scenario, panel_keyboard_scenario, panel_resize_scenario,
    row_focus_scenario, row_hover_scenario,
};
