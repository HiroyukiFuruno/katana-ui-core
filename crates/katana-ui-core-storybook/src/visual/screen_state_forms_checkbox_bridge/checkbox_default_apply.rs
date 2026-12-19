use super::{
    StorybookScreenState, apply_binary_choice_option, apply_checkbox_checked_state,
    checkbox_state_label,
};

impl StorybookScreenState {
    pub(in crate::visual) fn register_checkbox_reset(&mut self) {
        self.action_count += 1;
        let before = self.checkbox_state.checked || self.checkbox_secondary_state.checked;
        self.checkbox_state = apply_checkbox_checked_state(&self.checkbox_state, false);
        self.checkbox_secondary_state =
            apply_checkbox_checked_state(&self.checkbox_secondary_state, false);
        self.last_action = "checkbox_reset";
        self.last_event = "checked_changed";
        self.state_label = checkbox_state_label(before, false);
    }

    pub(in crate::visual) fn apply_checkbox_checked_preset_default(&mut self) {
        self.checkbox_state = apply_checkbox_checked_state(&self.checkbox_state, true);
        self.state_label = "checked=true";
    }

    pub(in crate::visual) fn apply_checkbox_disabled_preset_default(&mut self) {
        if let Some(primary) = apply_binary_choice_option(&self.checkbox_state, "disabled") {
            self.checkbox_state = primary;
        }
        if let Some(secondary) =
            apply_binary_choice_option(&self.checkbox_secondary_state, "disabled")
        {
            self.checkbox_secondary_state = secondary;
        }
        self.state_label = "disabled=true";
    }

    pub(in crate::visual) fn uses_default_checkbox_state(&self) -> bool {
        self.action_count == 0
            && self.last_action == "none"
            && self.last_event == "none"
            && self.state_label == "idle"
            && !self.checkbox_state.checked
            && !self.checkbox_secondary_state.checked
    }

    pub(in crate::visual) const fn is_checkbox_disabled(&self) -> bool {
        self.checkbox_state.disabled
    }
}
