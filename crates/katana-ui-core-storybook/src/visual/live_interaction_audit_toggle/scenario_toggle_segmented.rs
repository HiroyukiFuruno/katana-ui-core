use super::{
    CLICK_OFFSET, SEGMENTED_TOGGLE_PAGE, StorybookLiveInteractionScenario, TOGGLE_PAGE,
    apply_clickable_keyboard_activation_for_audit, apply_hover_at, component_body_pixel_diff,
    focus_clickable_at_for_audit, page_state, preview_detail, render_state, scenario,
    segmented_toggle_disabled_select_scenario, toggle_on_preset_first_click_returns_off_scenario,
};

pub(in super::super) fn scenarios(page: &'static str) -> Vec<StorybookLiveInteractionScenario> {
    if page == TOGGLE_PAGE {
        return vec![
            toggle_focus_scenario(),
            toggle_keyboard_scenario(),
            toggle_on_preset_first_click_returns_off_scenario(),
        ];
    }
    if page == SEGMENTED_TOGGLE_PAGE {
        return vec![
            segmented_toggle_hover_scenario(),
            segmented_toggle_focus_scenario(),
            segmented_toggle_keyboard_scenario(),
            segmented_toggle_disabled_select_scenario(),
        ];
    }
    Vec::new()
}

pub(super) fn segmented_toggle_hover_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(SEGMENTED_TOGGLE_PAGE);
    let before = render_state(SEGMENTED_TOGGLE_PAGE, &state);
    let target = preview_detail::component_action_hit_rect(SEGMENTED_TOGGLE_PAGE);
    let hovered = apply_hover_at(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(SEGMENTED_TOGGLE_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(SEGMENTED_TOGGLE_PAGE, &before, &after);
    let passed = hovered
        && state.screen_state.last_action == "segment_hover"
        && state.screen_state.last_event == "hover_start"
        && state.screen_state.state_label == "hover=true"
        && state.screen_state.segmented_toggle.hovered
        && body_pixel_diff > 0;
    scenario(
        SEGMENTED_TOGGLE_PAGE,
        "segmented_toggle_hover",
        "hover",
        hovered,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn segmented_toggle_focus_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(SEGMENTED_TOGGLE_PAGE);
    let before = render_state(SEGMENTED_TOGGLE_PAGE, &state);
    let target = preview_detail::component_action_hit_rect(SEGMENTED_TOGGLE_PAGE);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(SEGMENTED_TOGGLE_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(SEGMENTED_TOGGLE_PAGE, &before, &after);
    let passed = focused
        && state.screen_state.last_action == "segment_focus"
        && state.screen_state.last_event == "focus"
        && state.screen_state.state_label == "focus=true"
        && state.screen_state.is_button_focused()
        && state.screen_state.segmented_toggle.focused
        && body_pixel_diff > 0;
    scenario(
        SEGMENTED_TOGGLE_PAGE,
        "segmented_toggle_focus",
        "focus",
        focused,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn segmented_toggle_keyboard_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(SEGMENTED_TOGGLE_PAGE);
    let target = preview_detail::component_action_hit_rect(SEGMENTED_TOGGLE_PAGE);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before = render_state(SEGMENTED_TOGGLE_PAGE, &state);
    let activated = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(SEGMENTED_TOGGLE_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(SEGMENTED_TOGGLE_PAGE, &before, &after);
    let passed = focused
        && activated
        && state.screen_state.last_action == "segment_keyboard_select"
        && state.screen_state.last_event == "segmented_toggle_selected"
        && state.screen_state.state_label == "segment=1"
        && state.screen_state.segmented_toggle.selected_index == 1
        && body_pixel_diff > 0;
    scenario(
        SEGMENTED_TOGGLE_PAGE,
        "segmented_toggle_keyboard_select",
        "keyboard",
        activated,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn toggle_focus_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(TOGGLE_PAGE);
    let before = render_state(TOGGLE_PAGE, &state);
    let target = preview_detail::component_action_hit_rect(TOGGLE_PAGE);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(TOGGLE_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(TOGGLE_PAGE, &before, &after);
    let passed = focused
        && state.screen_state.is_button_focused()
        && state.screen_state.last_action == "toggle_focus"
        && state.screen_state.last_event == "toggle_focused"
        && body_pixel_diff > 0;
    scenario(
        TOGGLE_PAGE,
        "toggle_focus",
        "focus",
        focused,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn toggle_keyboard_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(TOGGLE_PAGE);
    let target = preview_detail::component_action_hit_rect(TOGGLE_PAGE);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before = render_state(TOGGLE_PAGE, &state);
    let typed = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(TOGGLE_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(TOGGLE_PAGE, &before, &after);
    let passed = focused
        && typed
        && state.screen_state.last_action == "toggle_keyboard_toggle"
        && state.screen_state.last_event == "toggle_changed"
        && state.screen_state.state_label == "checked=true"
        && body_pixel_diff > 0;
    scenario(
        TOGGLE_PAGE,
        "toggle_keyboard_toggle",
        "keyboard",
        typed,
        passed,
        body_pixel_diff,
        &state,
    )
}
