use super::{
    CLICK_OFFSET, SETTINGS_LIST_PAGE, StorybookLiveInteractionScenario, TREE_VIEW_PAGE,
    apply_clickable_keyboard_activation_for_audit, apply_hover_at,
    apply_settings_list_scroll_for_audit, apply_tree_view_scroll_for_audit,
    component_body_pixel_diff, focus_clickable_at_for_audit, page_state, render_state, scenario,
};

pub(super) fn settings_list_keyboard_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(SETTINGS_LIST_PAGE);
    let target = crate::visual::preview_detail::component_action_hit_rect(SETTINGS_LIST_PAGE);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before = render_state(SETTINGS_LIST_PAGE, &state);
    let activated = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(SETTINGS_LIST_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(SETTINGS_LIST_PAGE, &before, &after);
    let passed = focused
        && activated
        && state.screen_state.last_action == "settings_keyboard_next"
        && state.screen_state.last_event == "settings_field_focused"
        && state.screen_state.state_label == "focus=next"
        && body_pixel_diff > 0;
    scenario(
        SETTINGS_LIST_PAGE,
        "settings_list_keyboard_next",
        "keyboard",
        activated,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn settings_list_scroll_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(SETTINGS_LIST_PAGE);
    let before = render_state(SETTINGS_LIST_PAGE, &state);
    let target = crate::visual::preview_detail::component_action_hit_rect(SETTINGS_LIST_PAGE);
    let scrolled = apply_settings_list_scroll_for_audit(
        &mut state,
        target.x + CLICK_OFFSET,
        target.y + CLICK_OFFSET,
    );
    let after = render_state(SETTINGS_LIST_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(SETTINGS_LIST_PAGE, &before, &after);
    let passed = scrolled
        && state.screen_state.last_action == "settings_scroll"
        && state.screen_state.last_event == "scroll_by"
        && state.screen_state.state_label == "scroll=1"
        && body_pixel_diff > 0;
    scenario(
        SETTINGS_LIST_PAGE,
        "settings_list_scroll",
        "scroll",
        scrolled,
        passed,
        body_pixel_diff,
        &state,
    )
}

#[path = "live_interaction_audit_toolbar_tree_settings/scenario_tree_view.rs"]
mod scenario_tree_view;
pub(super) use scenario_tree_view::{
    settings_list_focus_scenario, settings_list_hover_scenario, tree_view_focus_scenario,
    tree_view_hover_scenario, tree_view_keyboard_scenario, tree_view_scroll_scenario,
};
