use super::super::screen_state::StorybookScreenState;

use super::super::screen_state_forms::{
    apply_binary_choice_focus, apply_binary_choice_option, apply_checkbox_checked_state,
    checkbox_state_label,
};

use katana_ui_core::state::UiComponentState;

#[cfg(test)]
mod tests {
    use super::StorybookScreenState;

    #[test]
    fn disabled_checkbox_read_reports_the_disabled_state() {
        let mut state = StorybookScreenState::default();
        state.checkbox_state.disabled = true;
        state.register_checkbox_state_read();

        assert_eq!("disabled=true", state.state_label);
    }
}

#[path = "screen_state_forms_checkbox_bridge/checkbox_default_apply.rs"]
mod checkbox_default_apply;

#[path = "screen_state_forms_checkbox_bridge/checkbox_at_state.rs"]
mod checkbox_at_state;
