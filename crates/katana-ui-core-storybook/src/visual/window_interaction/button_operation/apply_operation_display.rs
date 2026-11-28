use super::{
    StorybookButtonOperation as Operation, StorybookWindowState, disabled_preview_action_is_blocked,
};

pub(super) fn apply(operation: &Operation, state: &mut StorybookWindowState) -> bool {
    match operation {
        Operation::LightTheme => state.theme_id = "light",
        Operation::DarkTheme => state.theme_id = "dark",
        Operation::Preset(index) => state.select_preset(*index),
        Operation::PreviewButton => state
            .screen_state
            .register_button_click(state.selected_page),
        Operation::PreviewComponent => apply_preview_component_action(state),
        Operation::ButtonOption(control) => {
            state.select_preset(crate::visual::button_options::preset_index_for_control(
                *control,
            ));
            state.screen_state.register_button_option(*control);
        }
        _ => return false,
    }
    true
}

fn apply_preview_component_action(state: &mut StorybookWindowState) {
    if disabled_preview_action_is_blocked(state) {
        return;
    }
    if state.selected_page == "modal" {
        state.screen_state.register_modal_escape_close();
        return;
    }
    state
        .screen_state
        .register_preview_action(state.selected_page);
}
