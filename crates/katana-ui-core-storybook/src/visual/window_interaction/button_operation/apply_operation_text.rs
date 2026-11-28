use super::{StorybookButtonOperation as Operation, StorybookWindowState, component_instance};

pub(super) fn apply(operation: &Operation, state: &mut StorybookWindowState) -> bool {
    match operation {
        Operation::TextInputFocus {
            initial_value,
            readonly,
        } => {
            state.screen_state.register_text_input_focus_for(
                component_instance(state),
                initial_value,
                *readonly,
            );
        }
        Operation::TextInputClearAction {
            initial_value,
            readonly,
        } => {
            state.screen_state.register_text_input_clear_action_for(
                component_instance(state),
                initial_value,
                *readonly,
            );
        }
        Operation::TextInputIconButton => state.screen_state.register_text_input_icon_button(),
        Operation::TextAreaFocus { readonly, disabled } => {
            state.screen_state.register_text_area_focus_for(
                component_instance(state),
                *readonly,
                *disabled,
            );
        }
        Operation::TextAreaClearAction { readonly, disabled } => {
            state.screen_state.register_text_area_clear_action_for(
                component_instance(state),
                *readonly,
                *disabled,
            );
        }
        Operation::TextAreaIconButton => state.screen_state.register_text_area_icon_button(),
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::{Operation, StorybookWindowState, apply};

    #[test]
    fn text_dispatch_rejects_a_non_text_operation_without_mutating_state() {
        let mut state = StorybookWindowState::default();
        let before = state.clone();

        assert!(!apply(&Operation::DarkTheme, &mut state));
        assert_eq!(before, state);
    }
}
