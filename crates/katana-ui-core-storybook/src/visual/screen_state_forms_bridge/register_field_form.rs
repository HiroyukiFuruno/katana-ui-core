use super::{
    StorybookScreenState, StorybookUiOptionContract, apply_binary_choice_option,
    format_setting_action, format_setting_event, semantic_setting_state,
};
#[cfg(test)]
use katana_ui_core::state::UiComponentState;

impl StorybookScreenState {
    pub(in super::super) const fn is_radio_focused(&self) -> bool {
        self.radio_state.interaction.focused
    }

    pub(in super::super) const fn has_radio_selection(&self) -> bool {
        self.radio_state.interaction.has_selection
    }

    pub(in crate::visual) fn register_binary_choice_contract_setting(
        &mut self,
        page: &str,
        option: StorybookUiOptionContract,
    ) -> bool {
        if !matches!(page, "checkbox" | "radio") {
            return false;
        }
        if !self.apply_binary_choice_state(page, option.setting) {
            return false;
        }
        self.settings_revision += 1;
        self.last_action = format_setting_action(option.setting);
        self.last_event = format_setting_event(page);
        self.last_setting = option.setting;
        self.last_setting_value = option.after;
        self.state_label = semantic_setting_state(page, option);
        true
    }

    pub(in crate::visual) fn register_toggle_contract_setting(
        &mut self,
        option: StorybookUiOptionContract,
    ) -> bool {
        if option.setting == "checked" {
            self.toggle_checked = option.after == "true";
            self.toggle_checked_overridden = true;
        }
        self.settings_revision += 1;
        self.last_action = format_setting_action(option.setting);
        self.last_event = format_setting_event("toggle");
        self.last_setting = option.setting;
        self.last_setting_value = option.after;
        self.state_label = semantic_setting_state("toggle", option);
        true
    }

    pub(in crate::visual) fn apply_toggle_checked_preset_default(&mut self) {
        self.toggle_checked = true;
        self.toggle_checked_overridden = true;
        self.state_label = "checked=true";
    }

    pub(in crate::visual) fn uses_default_toggle_state(&self) -> bool {
        self.action_count == 0
            && self.last_action == "none"
            && self.last_event == "none"
            && self.state_label == "idle"
            && !self.toggle_checked
            && !self.toggle_checked_overridden
    }

    pub(in crate::visual) fn register_form_field_contract_setting(
        &mut self,
        option: StorybookUiOptionContract,
    ) -> bool {
        match option.setting {
            "form_field.invalid" => self.register_form_field_validate_option(option),
            "form_field.helper_text" => self.register_form_field_helper_option(option),
            "form_field.required" => self.register_form_field_required_option(option),
            _ => return false,
        }
        true
    }

    pub(super) fn register_form_field_validate_option(
        &mut self,
        option: StorybookUiOptionContract,
    ) {
        self.settings_revision += 1;
        self.last_action = "field_validate";
        self.last_event = "validation_changed";
        self.last_setting = option.setting;
        self.last_setting_value = option.after;
        self.state_label = "form_field.invalid=true";
    }

    pub(super) fn register_form_field_helper_option(&mut self, option: StorybookUiOptionContract) {
        self.settings_revision += 1;
        self.last_action = "form_field_helper_text";
        self.last_event = "helper_text_changed";
        self.last_setting = option.setting;
        self.last_setting_value = option.after;
        self.state_label = "form_field.helper_text=long";
    }

    pub(super) fn register_form_field_required_option(
        &mut self,
        option: StorybookUiOptionContract,
    ) {
        self.settings_revision += 1;
        self.last_action = "form_field_required";
        self.last_event = "required_changed";
        self.last_setting = option.setting;
        self.last_setting_value = option.after;
        self.state_label = "form_field.required=true";
    }

    pub(super) fn apply_binary_choice_state(&mut self, page: &str, setting: &str) -> bool {
        let target = match page {
            "checkbox" => &mut self.checkbox_state,
            "radio" => &mut self.radio_state,
            _ => return false,
        };
        let Some(next) = apply_binary_choice_option(target, setting) else {
            return false;
        };
        *target = next;
        true
    }

    #[cfg(test)]
    pub(in crate::visual) fn radio_state_snapshot(&self) -> &UiComponentState {
        &self.radio_state
    }
}
