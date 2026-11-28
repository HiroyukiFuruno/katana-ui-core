use super::{StorybookButtonOperation, StorybookWindowState};

#[path = "apply_operation_display.rs"]
mod display;
#[path = "apply_operation_menu.rs"]
mod menu;
#[path = "apply_operation_navigation.rs"]
mod navigation;
#[path = "apply_operation_search_menu.rs"]
mod search_menu;
#[path = "apply_operation_selection.rs"]
mod selection;
#[path = "apply_operation_structure.rs"]
mod structure;
#[path = "apply_operation_text.rs"]
mod text;

pub(super) fn apply(operation: StorybookButtonOperation, state: &mut StorybookWindowState) -> bool {
    let operation = &operation;
    display::apply(operation, state)
        || structure::apply(operation, state)
        || selection::apply(operation, state)
        || search_menu::apply(operation, state)
        || navigation::apply(operation, state)
        || text::apply(operation, state)
}

pub(super) fn component_instance(state: &StorybookWindowState) -> &'static str {
    super::super::component_instance_id_for_page(state.selected_page, state.selected_instance_id)
}

pub(super) fn disabled_preview_action_is_blocked(state: &StorybookWindowState) -> bool {
    const DISABLED_PRESET_INDEX: usize = 2;
    const CHIP_DISABLED_PRESET_INDEX: usize = 8;
    match state.selected_page {
        "checkbox" => {
            state.screen_state.is_checkbox_disabled() || state.preset_index == DISABLED_PRESET_INDEX
        }
        "radio" => state.screen_state.is_radio_disabled(),
        "chip" => state.preset_index == CHIP_DISABLED_PRESET_INDEX,
        "toggle" | "segmented-toggle" => state.preset_index == DISABLED_PRESET_INDEX,
        _ => false,
    }
}

pub(super) fn menu_selected_label(index: usize) -> &'static str {
    match index {
        0 => "selected=open",
        1 => "selected=close",
        _ => "selected=unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::{StorybookButtonOperation, StorybookWindowState, apply};
    use crate::visual::panel_screen_state::PanelChildKey;

    #[test]
    fn button_operation_dispatches_theme_panel_and_every_menu_label_boundary() {
        let mut state = StorybookWindowState::default();
        assert!(apply(StorybookButtonOperation::DarkTheme, &mut state));
        assert_eq!("dark", state.theme_id);
        assert!(apply(
            StorybookButtonOperation::PanelChild(PanelChildKey::Preview),
            &mut state
        ));
        assert_eq!("panel_active_select", state.screen_state.last_action);
        state.screen_state.selection.select_open = true;
        assert!(apply(StorybookButtonOperation::MenuClose, &mut state));
        assert_eq!("menu_close", state.screen_state.last_action);
        assert!(apply(StorybookButtonOperation::MenuSelect(0), &mut state));
        assert_eq!("selected=open", state.screen_state.state_label);
        assert!(apply(StorybookButtonOperation::MenuSelect(99), &mut state));
        assert_eq!("selected=unknown", state.screen_state.state_label);
    }
}
