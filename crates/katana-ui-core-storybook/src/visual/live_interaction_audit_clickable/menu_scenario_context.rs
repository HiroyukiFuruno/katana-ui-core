use super::{
    BUTTON_PAGES, CLICK_OFFSET, CONTEXT_MENU_PAGE, LayoutRect, MENU_BUTTON_PAGE, MENU_PAGE,
    SHORTCUT_COMBO_PAGE, StorybookLiveInteractionScenario,
    apply_clickable_keyboard_activation_for_audit, button_focus_scenario, button_keyboard_scenario,
    component_body_pixel_diff, dedicated_context_menu_popup, dedicated_dod_molecule_menu,
    focus_clickable_at_for_audit, menu_button_focus_scenario, menu_button_keyboard_open_scenario,
    page_state, preview_detail, render_state, scenario, shortcut,
};

pub(in super::super) fn scenarios(page: &'static str) -> Vec<StorybookLiveInteractionScenario> {
    if page == SHORTCUT_COMBO_PAGE {
        return shortcut::scenarios();
    }
    if page == CONTEXT_MENU_PAGE {
        return vec![
            context_menu_focus_scenario(),
            context_menu_keyboard_select_scenario(),
        ];
    }
    if page == MENU_PAGE {
        return vec![menu_focus_scenario(), menu_keyboard_open_scenario()];
    }
    if page == MENU_BUTTON_PAGE {
        return vec![
            menu_button_focus_scenario(),
            menu_button_keyboard_open_scenario(),
        ];
    }
    if !BUTTON_PAGES.contains(&page) {
        return Vec::new();
    }
    vec![button_focus_scenario(page), button_keyboard_scenario(page)]
}

pub(super) fn context_menu_focus_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(CONTEXT_MENU_PAGE);
    let before = render_state(CONTEXT_MENU_PAGE, &state);
    let target = context_menu_focus_target();
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(CONTEXT_MENU_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(CONTEXT_MENU_PAGE, &before, &after);
    let passed = focused
        && state.screen_state.last_action == "context_menu_focus"
        && state.screen_state.last_event == "context_menu_focused"
        && state.screen_state.is_button_focused()
        && body_pixel_diff > 0;
    scenario(
        CONTEXT_MENU_PAGE,
        "context_menu_focus",
        "focus",
        focused,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn context_menu_keyboard_select_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(CONTEXT_MENU_PAGE);
    let target = context_menu_focus_target();
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before = render_state(CONTEXT_MENU_PAGE, &state);
    let activated = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(CONTEXT_MENU_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(CONTEXT_MENU_PAGE, &before, &after);
    let passed = focused
        && activated
        && state.screen_state.last_action == "context_menu_keyboard_select"
        && state.screen_state.last_event == "context_menu_item_selected"
        && state.screen_state.state_label == "context_menu.selected=[1]"
        && body_pixel_diff > 0;
    scenario(
        CONTEXT_MENU_PAGE,
        "context_menu_keyboard_select",
        "keyboard",
        activated,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn context_menu_focus_target() -> LayoutRect {
    let component = preview_detail::component_action_hit_rect(CONTEXT_MENU_PAGE);
    dedicated_context_menu_popup::insert_row_rect(component.x, component.y)
}

pub(super) fn menu_focus_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(MENU_PAGE);
    let before = render_state(MENU_PAGE, &state);
    let target = dedicated_dod_molecule_menu::first_row_rect(
        preview_detail::component_action_hit_rect(MENU_PAGE),
    );
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(MENU_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(MENU_PAGE, &before, &after);
    let passed = focused
        && state.screen_state.last_action == "menu_focus"
        && state.screen_state.last_event == "menu_focused"
        && state.screen_state.is_button_focused()
        && body_pixel_diff > 0;
    scenario(
        MENU_PAGE,
        "menu_focus",
        "focus",
        focused,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn menu_keyboard_open_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(MENU_PAGE);
    let target = dedicated_dod_molecule_menu::first_row_rect(
        preview_detail::component_action_hit_rect(MENU_PAGE),
    );
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before = render_state(MENU_PAGE, &state);
    let activated = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(MENU_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(MENU_PAGE, &before, &after);
    let passed = focused
        && activated
        && state.screen_state.last_action == "menu_keyboard_open"
        && state.screen_state.last_event == "menu_opened"
        && state.screen_state.selection.select_open
        && body_pixel_diff > 0;
    scenario(
        MENU_PAGE,
        "menu_keyboard_open",
        "keyboard",
        activated,
        passed,
        body_pixel_diff,
        &state,
    )
}
