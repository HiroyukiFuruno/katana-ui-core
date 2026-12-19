use super::{
    MouseButton, NavigationRow, StorybookWindowInput, StorybookWindowState, button_operation_at,
    clickable_operation, component_instance_id_for_page, context_click,
    dedicated_context_menu_popup, preview_detail, row_from_click, tabs_drag,
};
#[cfg(test)]
use crate::visual::window_interaction::text_area_resize;

pub(in super::super) fn apply_clipboard_paste_text(
    state: &mut StorybookWindowState,
    text: &str,
) -> bool {
    match state.selected_page {
        "text-input" => {
            let readonly = state.preset_index == 2;
            let instance =
                component_instance_id_for_page(state.selected_page, state.selected_instance_id);
            state
                .screen_state
                .register_text_input_paste_for(instance, text, readonly)
        }
        "text-area" => {
            let instance =
                component_instance_id_for_page(state.selected_page, state.selected_instance_id);
            state
                .screen_state
                .register_text_area_paste_for(instance, text)
        }
        _ => false,
    }
}

#[cfg(all(not(test), target_os = "macos"))]
pub(super) fn write_clipboard_text(text: &str) -> Result<(), std::io::Error> {
    crate::system::ProcessCommand::write_stdin("pbcopy", text.as_bytes())
}

#[cfg(all(not(test), not(target_os = "macos")))]
pub(super) fn write_clipboard_text(_text: &str) -> Result<(), std::io::Error> {
    Ok(())
}

pub(in super::super) fn apply_click(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if let Some(command) = context_click::context_menu_command_at(state, x, y) {
        match command {
            dedicated_context_menu_popup::ContextMenuPreviewCommand::OpenInsertSubmenu => {
                state.screen_state.register_context_menu_submenu();
            }
            dedicated_context_menu_popup::ContextMenuPreviewCommand::SelectLink => {
                state.screen_state.register_context_menu_select_link();
            }
        }
        return true;
    }
    if let Some(command) = context_click::tabs_context_command_at(state, x, y) {
        state.screen_state.register_tabs_context_command(command);
        return true;
    }
    if let Some(operation) = button_operation_at(state, x, y) {
        return operation.apply(state);
    }
    let logical_navigation_y = state.panel_scroll.offset_with_max(
        super::super::panel_scroll_state::PanelScrollRegion::Navigation,
        super::super::panel_scroll_state::PanelScrollOverflowModel::max_scroll_y_for(
            super::super::panel_scroll_state::PanelScrollRegion::Navigation,
            state.selected_page,
            state.tree_expansion,
        ),
    );
    if let Some(row) = row_from_click(x, y + logical_navigation_y, state.tree_expansion) {
        match row {
            NavigationRow::Group(group) => state.tree_expansion.toggle(group),
            NavigationRow::Section { group, section } => {
                state.tree_expansion.toggle_section(group, section)
            }
            NavigationRow::Page { page, .. } => state.select_page(page),
            NavigationRow::PageWithoutSection { page, .. } => state.select_page(page),
        }
        return true;
    }
    false
}

pub(super) fn click_started(
    window: &impl StorybookWindowInput,
    button: MouseButton,
    mouse_was_down: &mut bool,
) -> bool {
    let mouse_down = window.mouse_down(button);
    let started = mouse_down && !*mouse_was_down;
    *mouse_was_down = mouse_down;
    started
}

#[cfg(test)]
pub(in super::super) fn apply_text_area_resize_drag_at_for_test(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    text_area_resize::apply_drag_at(state, x, y)
}

#[cfg(test)]
pub(in super::super) fn start_tabs_drag_at_for_test(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    tabs_drag::start_at(state, x, y)
}

pub(in super::super) fn start_tabs_drag_at_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    tabs_drag::start_at(state, x, y)
}

#[cfg(test)]
pub(in super::super) fn apply_tabs_drag_at_for_test(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    tabs_drag::apply_drag_at(state, x, y)
}

pub(in super::super) fn apply_tabs_drag_at_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    tabs_drag::apply_drag_at(state, x, y)
}

#[cfg(test)]
pub(in super::super) fn release_tabs_drag_for_test(state: &mut StorybookWindowState) -> bool {
    tabs_drag::release(state)
}

pub(in super::super) fn release_tabs_drag_for_audit(state: &mut StorybookWindowState) -> bool {
    tabs_drag::release(state)
}

pub(in super::super) fn apply_clickable_keyboard_activation_for_audit(
    state: &mut StorybookWindowState,
) -> bool {
    clickable_operation::keyboard_activate(state)
}

pub(in super::super) fn apply_slide_drag_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "slide-control" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("slide-control").contains(x, y) {
        return false;
    }
    state.screen_state.register_slide_drag();
    true
}
