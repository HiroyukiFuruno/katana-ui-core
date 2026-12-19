use super::{
    CLICK_OFFSET, SHORTCUT_COMBO_PAGE, StorybookLiveInteractionScenario, THEME_TOKENS_PAGE,
    apply_clickable_keyboard_activation_for_audit, apply_hover_at,
    apply_theme_tokens_resize_for_audit, component_body_pixel_diff, focus_clickable_at_for_audit,
    page_state, render_state, scenario,
};

pub(super) fn theme_tokens_keyboard_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(THEME_TOKENS_PAGE);
    let target = crate::visual::preview_detail::component_action_hit_rect(THEME_TOKENS_PAGE);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before = render_state(THEME_TOKENS_PAGE, &state);
    let activated = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(THEME_TOKENS_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(THEME_TOKENS_PAGE, &before, &after);
    let passed = focused
        && activated
        && state.screen_state.last_action == "theme_token_keyboard_light"
        && state.screen_state.last_event == "theme_changed"
        && state.screen_state.state_label == "keyboard=light"
        && state
            .screen_state
            .live
            .theme_tokens
            .keyboard_selected_light()
        && body_pixel_diff > 0;
    scenario(
        THEME_TOKENS_PAGE,
        "theme_token_keyboard_light",
        "keyboard",
        activated,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn theme_tokens_resize_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(THEME_TOKENS_PAGE);
    let before = render_state(THEME_TOKENS_PAGE, &state);
    let target = crate::visual::preview_detail::component_action_hit_rect(THEME_TOKENS_PAGE);
    let resized = apply_theme_tokens_resize_for_audit(
        &mut state,
        target.x + CLICK_OFFSET,
        target.y + CLICK_OFFSET,
    );
    let after = render_state(THEME_TOKENS_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(THEME_TOKENS_PAGE, &before, &after);
    let passed = resized
        && state.screen_state.last_action == "theme_token_resize_spacing"
        && state.screen_state.last_event == "theme_spacing_changed"
        && state.screen_state.state_label == "resize=spacing"
        && state.screen_state.live.theme_tokens.resized()
        && body_pixel_diff > 0;
    scenario(
        THEME_TOKENS_PAGE,
        "theme_token_resize_spacing",
        "resize",
        resized,
        passed,
        body_pixel_diff,
        &state,
    )
}

#[path = "live_interaction_audit_toolbar_shortcut_theme/scenario_combo_shortcut.rs"]
mod scenario_combo_shortcut;
pub(super) use scenario_combo_shortcut::{
    shortcut_combo_focus_scenario, shortcut_combo_hover_scenario, shortcut_combo_keyboard_scenario,
    theme_tokens_focus_scenario, theme_tokens_hover_scenario,
};
