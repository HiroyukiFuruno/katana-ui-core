use super::StorybookWindowState;
use crate::visual::button_options;

#[path = "clickable_operation/focus_operation.rs"]
mod focus_operation;
#[path = "clickable_operation/structured_operation.rs"]
mod structured_operation;

const DISABLED_PRESET_INDEX: usize = 2;
const CHIP_DISABLED_PRESET_INDEX: usize = 8;
const CLICK_OFFSET: usize = 4;

pub(super) fn focus_at(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    focus_operation::focus_at(state, x, y)
}

pub(super) fn keyboard_activate(state: &mut StorybookWindowState) -> bool {
    activate_basic_controls(state)
        || activate_overlays_and_navigation(state)
        || activate_misc_components(state)
        || structured_operation::keyboard_activate(state)
        || activate_button(state)
}

fn activate_basic_controls(state: &mut StorybookWindowState) -> bool {
    match state.selected_page {
        "checkbox" => state
            .screen_state
            .register_checkbox_keyboard_toggle(state.preset_index == DISABLED_PRESET_INDEX),
        "radio" => state.screen_state.register_radio_keyboard_select(),
        "toggle" => state
            .screen_state
            .register_toggle_keyboard_toggle(state.preset_index == DISABLED_PRESET_INDEX),
        "slide-control" => state.screen_state.register_slide_keyboard_increment(),
        "card" => state.screen_state.register_card_keyboard_activation(),
        "list" => state.screen_state.register_list_keyboard_next(),
        _ => return false,
    }
    true
}

fn activate_overlays_and_navigation(state: &mut StorybookWindowState) -> bool {
    match state.selected_page {
        "breadcrumb" => state.screen_state.register_breadcrumb_keyboard_next(),
        "context-menu" => state.screen_state.register_context_menu_keyboard_select(),
        "menu" => state.screen_state.register_menu_keyboard_open(),
        "menu-button" => state
            .screen_state
            .register_menu_button_keyboard_open(state.preset_index == DISABLED_PRESET_INDEX),
        "modal" => return state.screen_state.register_modal_keyboard_escape(),
        "modal-overlay" => state.screen_state.register_modal_overlay_keyboard_escape(),
        "toolbar" => state.screen_state.register_toolbar_keyboard_activation(),
        "chip" => state
            .screen_state
            .register_chip_keyboard_dismiss(state.preset_index == CHIP_DISABLED_PRESET_INDEX),
        _ => return false,
    }
    true
}

fn activate_misc_components(state: &mut StorybookWindowState) -> bool {
    match state.selected_page {
        "accordion" => state.screen_state.register_accordion_keyboard_toggle(),
        "code-diff" => state.screen_state.register_code_diff_keyboard_expand(),
        "combo-box" => state.screen_state.register_selection_action(
            crate::visual::selection_screen_state::SelectionScreenAction::ComboKeyboardSelect,
        ),
        _ => return false,
    }
    true
}

fn activate_button(state: &mut StorybookWindowState) -> bool {
    if !button_options::is_button_page(state.selected_page) {
        return false;
    }
    state
        .screen_state
        .register_button_keyboard_activation(state.selected_page);
    true
}
