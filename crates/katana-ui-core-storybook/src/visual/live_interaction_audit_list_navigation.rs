use super::{
    CLICK_OFFSET, StorybookLiveInteractionScenario, component_body_pixel_diff, page_state,
    render_state, scenario,
};

use crate::visual::preview_detail;

use crate::visual::window_interaction::{
    apply_clickable_keyboard_activation_for_audit, apply_hover_at,
    apply_settings_list_scroll_for_audit, apply_side_menu_scroll_for_audit,
    focus_clickable_at_for_audit,
};

const SETTINGS_LIST_PAGE: &str = "settings-list";

const SIDE_MENU_PAGE: &str = "side-menu";

fn side_menu_focus_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(SIDE_MENU_PAGE);
    let before = render_state(SIDE_MENU_PAGE, &state);
    let target = preview_detail::component_action_hit_rect(SIDE_MENU_PAGE);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(SIDE_MENU_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(SIDE_MENU_PAGE, &before, &after);
    let passed = focused
        && state.screen_state.last_action == "side_menu_focus"
        && state.screen_state.last_event == "focus"
        && state.screen_state.state_label == "route=none focus=0"
        && state.screen_state.is_button_focused()
        && body_pixel_diff > 0;
    scenario(
        SIDE_MENU_PAGE,
        "side_menu_focus",
        "focus",
        focused,
        passed,
        body_pixel_diff,
        &state,
    )
}

fn side_menu_keyboard_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(SIDE_MENU_PAGE);
    let target = preview_detail::component_action_hit_rect(SIDE_MENU_PAGE);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before = render_state(SIDE_MENU_PAGE, &state);
    let activated = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(SIDE_MENU_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(SIDE_MENU_PAGE, &before, &after);
    let passed = focused
        && activated
        && state.screen_state.last_action == "side_menu_keyboard_next"
        && state.screen_state.last_event == "set_selected_index"
        && state.screen_state.state_label == "route=1 focus=1"
        && body_pixel_diff > 0;
    scenario(
        SIDE_MENU_PAGE,
        "side_menu_keyboard_next",
        "keyboard",
        activated,
        passed,
        body_pixel_diff,
        &state,
    )
}

fn side_menu_scroll_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(SIDE_MENU_PAGE);
    let before = render_state(SIDE_MENU_PAGE, &state);
    let target = preview_detail::component_action_hit_rect(SIDE_MENU_PAGE);
    let scrolled = apply_side_menu_scroll_for_audit(
        &mut state,
        target.x + CLICK_OFFSET,
        target.y + CLICK_OFFSET,
    );
    let after = render_state(SIDE_MENU_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(SIDE_MENU_PAGE, &before, &after);
    let passed = scrolled
        && state.screen_state.last_action == "side_menu_scroll"
        && state.screen_state.last_event == "scroll_by"
        && state.screen_state.state_label == "scroll=1"
        && body_pixel_diff > 0;
    scenario(
        SIDE_MENU_PAGE,
        "side_menu_scroll",
        "scroll",
        scrolled,
        passed,
        body_pixel_diff,
        &state,
    )
}

#[path = "live_interaction_audit_list_navigation/scenario_list_settings.rs"]
mod scenario_list_settings;
pub(super) use scenario_list_settings::scenarios;
