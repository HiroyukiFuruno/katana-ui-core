use crate::visual::window_interaction::{
    apply_clickable_keyboard_activation_for_audit, focus_clickable_at_for_audit,
};

use crate::visual::{
    dedicated_context_menu_popup, dedicated_dod_molecule_menu, dedicated_menu_button,
    layout_metrics::LayoutRect, preview_detail,
};

use super::{
    StorybookLiveInteractionScenario, component_body_pixel_diff, page_state, render_state, scenario,
};

const BUTTON_PAGES: &[&str] = &["button", "text-button", "svg-button", "icon-text-button"];

const CONTEXT_MENU_PAGE: &str = "context-menu";

const MENU_PAGE: &str = "menu";

const MENU_BUTTON_PAGE: &str = "menu-button";

const SHORTCUT_COMBO_PAGE: &str = "shortcut-combo";

const CLICK_OFFSET: usize = 4;

#[path = "live_interaction_audit_clickable_shortcut.rs"]
mod shortcut;

fn menu_button_focus_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(MENU_BUTTON_PAGE);
    let before = render_state(MENU_BUTTON_PAGE, &state);
    let target = dedicated_menu_button::trigger_rect(preview_detail::component_action_hit_rect(
        MENU_BUTTON_PAGE,
    ));
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(MENU_BUTTON_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(MENU_BUTTON_PAGE, &before, &after);
    let passed = focused
        && state.screen_state.last_action == "menu_button_focus"
        && state.screen_state.last_event == "menu_button_focused"
        && state.screen_state.is_button_focused()
        && body_pixel_diff > 0;
    scenario(
        MENU_BUTTON_PAGE,
        "menu_button_focus",
        "focus",
        focused,
        passed,
        body_pixel_diff,
        &state,
    )
}

fn menu_button_keyboard_open_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(MENU_BUTTON_PAGE);
    let target = dedicated_menu_button::trigger_rect(preview_detail::component_action_hit_rect(
        MENU_BUTTON_PAGE,
    ));
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before = render_state(MENU_BUTTON_PAGE, &state);
    let activated = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(MENU_BUTTON_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(MENU_BUTTON_PAGE, &before, &after);
    let passed = focused
        && activated
        && state.screen_state.last_action == "menu_button_keyboard_open"
        && state.screen_state.last_event == "menu_button_opened"
        && state.screen_state.selection.select_open
        && body_pixel_diff > 0;
    scenario(
        MENU_BUTTON_PAGE,
        "menu_button_keyboard_open",
        "keyboard",
        activated,
        passed,
        body_pixel_diff,
        &state,
    )
}

fn button_focus_scenario(page: &'static str) -> StorybookLiveInteractionScenario {
    let mut state = page_state(page);
    let before = render_state(page, &state);
    let target = preview_detail::button_action_hit_rect(page);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(page, &state);
    let body_pixel_diff = component_body_pixel_diff(page, &before, &after);
    let passed = focused
        && state.screen_state.last_action == "button_focus"
        && state.screen_state.last_event == "button_focused"
        && state.screen_state.is_button_focused()
        && body_pixel_diff > 0;
    scenario(
        page,
        "button_focus",
        "focus",
        focused,
        passed,
        body_pixel_diff,
        &state,
    )
}

fn button_keyboard_scenario(page: &'static str) -> StorybookLiveInteractionScenario {
    let mut state = page_state(page);
    let target = preview_detail::button_action_hit_rect(page);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before = render_state(page, &state);
    let activated = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(page, &state);
    let body_pixel_diff = component_body_pixel_diff(page, &before, &after);
    let passed = focused
        && activated
        && state.screen_state.last_event.ends_with("_clicked")
        && state.screen_state.is_button_pressed()
        && body_pixel_diff > 0;
    scenario(
        page,
        "button_keyboard_activate",
        "keyboard",
        activated,
        passed,
        body_pixel_diff,
        &state,
    )
}

#[path = "live_interaction_audit_clickable/menu_scenario_context.rs"]
mod menu_scenario_context;
pub(super) use menu_scenario_context::scenarios;
