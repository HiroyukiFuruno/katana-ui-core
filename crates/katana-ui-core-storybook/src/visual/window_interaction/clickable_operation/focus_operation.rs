use super::super::StorybookWindowState;
use super::{
    CHIP_DISABLED_PRESET_INDEX, CLICK_OFFSET, DISABLED_PRESET_INDEX, structured_operation,
};
use crate::visual::{
    button_options, dedicated_breadcrumb, dedicated_chip, dedicated_context_menu_popup,
    dedicated_dod_form_binary_choice_live, dedicated_dod_molecule_menu, dedicated_menu_button,
    preview_detail,
};

pub(super) fn focus_at(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    focus_binary_choice(state, x, y)
        || focus_standard_component(state, x, y)
        || focus_special_target(state, x, y)
        || structured_operation::focus_at(state, x, y)
        || focus_chip(state, x, y)
        || focus_button(state, x, y)
}

fn focus_binary_choice(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    let component = match state.selected_page {
        "checkbox" | "radio" => preview_detail::component_action_hit_rect(state.selected_page),
        _ => return false,
    };
    if state.selected_page == "checkbox" {
        for index in 0..2 {
            if dedicated_dod_form_binary_choice_live::row_rect(index, component.x, component.y)
                .contains(x, y)
            {
                state
                    .screen_state
                    .register_checkbox_focus_at(index, state.preset_index == DISABLED_PRESET_INDEX);
                return true;
            }
        }
        return false;
    }
    if !dedicated_dod_form_binary_choice_live::row_rect(0, component.x, component.y).contains(x, y)
    {
        return false;
    }
    state.screen_state.register_radio_focus();
    true
}

fn focus_standard_component(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    let page = state.selected_page;
    let component = preview_detail::component_action_hit_rect(page);
    if !component.contains(x, y) {
        return false;
    }
    match page {
        "toggle" => state
            .screen_state
            .register_toggle_focus(state.preset_index == DISABLED_PRESET_INDEX),
        "slide-control" => state.screen_state.register_slide_focus(),
        "card" => state.screen_state.register_card_focus(),
        "list" => state.screen_state.register_list_focus(),
        "toast-stack-manager" => state.screen_state.register_toast_stack_focus_pause(),
        "modal-overlay" => state.screen_state.register_modal_overlay_focus(),
        "toolbar" => state.screen_state.register_toolbar_focus(),
        "form-field" => state.screen_state.register_form_field_focus_link(),
        "accordion" => state.screen_state.register_accordion_focus(),
        "code-diff" => state.screen_state.register_code_diff_focus(),
        "color-picker-rgba" => state.screen_state.register_color_picker_action(
            crate::visual::window_interaction::color_picker_operation::ColorPickerAction::Focus,
        ),
        "combo-box" => state.screen_state.register_selection_action(
            crate::visual::selection_screen_state::SelectionScreenAction::ComboFocus,
        ),
        _ => return false,
    }
    true
}

fn focus_special_target(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    let component = preview_detail::component_action_hit_rect(state.selected_page);
    match state.selected_page {
        "breadcrumb"
            if dedicated_breadcrumb::file_crumb_rect(component.x, component.y).contains(x, y) =>
        {
            state.screen_state.register_breadcrumb_focus(2);
        }
        "context-menu"
            if dedicated_context_menu_popup::insert_row_rect(component.x, component.y)
                .contains(x, y) =>
        {
            state.screen_state.register_context_menu_focus();
        }
        "menu" if dedicated_dod_molecule_menu::first_row_rect(component).contains(x, y) => {
            state.screen_state.register_menu_focus();
        }
        "menu-button" if dedicated_menu_button::trigger_rect(component).contains(x, y) => {
            state
                .screen_state
                .register_menu_button_focus(state.preset_index == DISABLED_PRESET_INDEX);
        }
        "tooltip"
            if crate::visual::dedicated_tooltip::anchor_hit_rect(state.preset_index)
                .contains(x, y) =>
        {
            state.screen_state.register_tooltip_focus_open();
        }
        "modal" if component.contains(x, y) => {
            return state.screen_state.register_modal_focus_trap();
        }
        _ => return false,
    }
    true
}

fn focus_chip(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if state.selected_page != "chip" {
        return false;
    }
    let component = preview_detail::component_action_hit_rect("chip");
    let chip_x = component.x + dedicated_chip::CHIP_X;
    let chip_y = component.y + dedicated_chip::CHIP_Y;
    if x < chip_x
        || y < chip_y
        || x >= chip_x + dedicated_chip::CHIP_WIDTH
        || y >= chip_y + dedicated_chip::CHIP_HEIGHT + CLICK_OFFSET
    {
        return false;
    }
    state
        .screen_state
        .register_chip_focus(state.preset_index == CHIP_DISABLED_PRESET_INDEX);
    true
}

fn focus_button(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if !button_options::is_button_page(state.selected_page)
        || !preview_detail::button_action_hit_rect(state.selected_page).contains(x, y)
    {
        return false;
    }
    state.screen_state.register_button_focus();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_focus_rejects_points_outside_every_specialized_surface() {
        for page in [
            "checkbox",
            "radio",
            "toggle",
            "slide-control",
            "card",
            "list",
            "breadcrumb",
            "context-menu",
            "menu",
            "menu-button",
            "toast-stack-manager",
            "tooltip",
            "modal",
            "modal-overlay",
            "toolbar",
            "form-field",
            "accordion",
            "code-diff",
            "color-picker-rgba",
            "combo-box",
            "chip",
            "button",
            "badge",
        ] {
            let mut state = StorybookWindowState {
                selected_page: page,
                ..StorybookWindowState::default()
            };
            assert!(!focus_at(&mut state, 0, 0), "{page}");
        }
    }

    #[test]
    fn standard_focus_rejects_an_unsupported_page_even_inside_its_component_bounds() {
        let mut state = StorybookWindowState {
            selected_page: "badge",
            ..StorybookWindowState::default()
        };
        let component = preview_detail::component_action_hit_rect("badge");

        assert!(!focus_standard_component(
            &mut state,
            component.x + component.width / 2,
            component.y + component.height / 2,
        ));
    }
}
