use super::{
    ALIGN_CENTER_PAGE, CLICK_OFFSET, GRID_PAGE, StorybookLiveInteractionScenario,
    apply_align_center_resize_for_audit, apply_clickable_keyboard_activation_for_audit,
    apply_grid_resize_for_audit, apply_hover_at, component_body_pixel_diff,
    focus_clickable_at_for_audit, page_state, render_state, scenario,
};

pub(super) fn align_center_keyboard_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(ALIGN_CENTER_PAGE);
    let target = crate::visual::preview_detail::component_action_hit_rect(ALIGN_CENTER_PAGE);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before = render_state(ALIGN_CENTER_PAGE, &state);
    let activated = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(ALIGN_CENTER_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(ALIGN_CENTER_PAGE, &before, &after);
    let passed = focused
        && activated
        && state.screen_state.last_action == "align_center_keyboard_measure"
        && state.screen_state.last_event == "alignment_changed"
        && state.screen_state.state_label == "keyboard=center"
        && body_pixel_diff > 0;
    scenario(
        ALIGN_CENTER_PAGE,
        "align_center_keyboard_measure",
        "keyboard",
        activated,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn align_center_resize_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(ALIGN_CENTER_PAGE);
    let before = render_state(ALIGN_CENTER_PAGE, &state);
    let target = crate::visual::preview_detail::component_action_hit_rect(ALIGN_CENTER_PAGE);
    let resized = apply_align_center_resize_for_audit(
        &mut state,
        target.x + CLICK_OFFSET,
        target.y + CLICK_OFFSET,
    );
    let after = render_state(ALIGN_CENTER_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(ALIGN_CENTER_PAGE, &before, &after);
    let passed = resized
        && state.screen_state.last_action == "align_center_resize"
        && state.screen_state.last_event == "layout_resized"
        && state.screen_state.state_label == "resize=center"
        && state.screen_state.live.layout.resized()
        && body_pixel_diff > 0;
    scenario(
        ALIGN_CENTER_PAGE,
        "align_center_resize",
        "resize",
        resized,
        passed,
        body_pixel_diff,
        &state,
    )
}

#[path = "live_interaction_audit_toolbar_layout_grid_align/scenario_grid_hover.rs"]
mod scenario_grid_hover;
pub(super) use scenario_grid_hover::{
    align_center_focus_scenario, align_center_hover_scenario, grid_focus_scenario,
    grid_hover_scenario, grid_keyboard_scenario, grid_resize_scenario,
};
