use super::{StorybookButtonOperation as Operation, StorybookWindowState, component_instance};

pub(super) fn apply(operation: &Operation, state: &mut StorybookWindowState) -> bool {
    match operation {
        Operation::PanelOption(control) => state.screen_state.register_panel_option(*control),
        Operation::PanelChild(panel) => state.screen_state.register_panel_active_child(*panel),
        Operation::ColorPicker(action) => state.screen_state.register_color_picker_action(*action),
        Operation::DiagnosticsList(action) => {
            state.screen_state.register_diagnostics_list_action(*action)
        }
        Operation::DragAndDrop(action) => state.screen_state.register_drag_and_drop_action(*action),
        Operation::DynamicArrayEditor(action) => state
            .screen_state
            .register_dynamic_array_editor_action(*action),
        Operation::Layout(action) => state.screen_state.register_layout_action(*action),
        Operation::PanelResize => state.screen_state.register_panel_resize(),
        Operation::ScrollArea(action) => state.screen_state.register_scroll_area_action(*action),
        Operation::SettingsList(action) => {
            state.screen_state.register_settings_list_action(*action)
        }
        Operation::SplitPane(action) => state.screen_state.register_split_pane_action(*action),
        Operation::ThemeTokens(action) => state.screen_state.register_theme_tokens_action(*action),
        Operation::SettingsOption {
            option,
            preset_index,
        } => apply_settings_option(state, *option, *preset_index),
        Operation::SelectionControl(action) => {
            state.screen_state.register_selection_action(*action)
        }
        _ => return false,
    }
    true
}

fn apply_settings_option(
    state: &mut StorybookWindowState,
    option: crate::visual::storybook_ui_option_contract::StorybookUiOptionContract,
    preset_index: Option<usize>,
) {
    if let Some(index) = preset_index {
        state.select_preset(index);
    }
    if state.selected_page == "theme-tokens" && option.setting == "theme.id" {
        state.theme_id = option.after;
    }
    let instance = component_instance(state);
    state
        .screen_state
        .register_settings_contract_change_for_instance(state.selected_page, instance, option);
}
