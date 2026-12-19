use super::{ComponentAction, Input, StorybookScreenState, UiAction};

impl StorybookScreenState {
    pub(in crate::visual) fn register_text_input_focus_for(
        &mut self,
        instance: &'static str,
        initial_value: &str,
        readonly: bool,
    ) {
        self.action_count += 1;
        self.text_inputs.focus(instance, initial_value, readonly);
        self.last_action = "text_input_focus";
        self.last_event = "text_input_focused";
        self.last_setting = "interaction.value";
        self.last_setting_value = "focus";
        self.state_label = if readonly {
            "focused=true readonly=true"
        } else {
            "focused=true"
        };
    }

    pub(in crate::visual) fn register_text_input_character_for(
        &mut self,
        instance: &'static str,
        value: char,
        readonly: bool,
    ) -> bool {
        if !self.text_input_focused_for(instance) {
            return false;
        }
        let mut next = self.text_input_value_for(instance).to_string();
        next.push(value);
        let Some(value) = self.apply_core_text_input_value(instance, next.as_str(), readonly)
        else {
            self.register_text_input_readonly_block();
            return true;
        };
        self.apply_text_input_value(instance, value.as_str(), "text_input_type");
        true
    }

    pub(in crate::visual) fn register_text_input_backspace_for(
        &mut self,
        instance: &'static str,
        readonly: bool,
    ) -> bool {
        if !self.text_input_focused_for(instance) {
            return false;
        }
        let mut next = self.text_input_value_for(instance).to_string();
        if next.pop().is_none() {
            return false;
        }
        let Some(value) = self.apply_core_text_input_value(instance, next.as_str(), readonly)
        else {
            self.register_text_input_readonly_block();
            return true;
        };
        self.apply_text_input_value(instance, value.as_str(), "text_input_delete_backward");
        true
    }

    pub(in crate::visual) fn register_text_input_paste_for(
        &mut self,
        instance: &'static str,
        text: &str,
        readonly: bool,
    ) -> bool {
        if !self.text_input_focused_for(instance) {
            return false;
        }
        let Some(state) = self.apply_core_text_input_paste(instance, text, readonly) else {
            self.register_text_input_readonly_block();
            return true;
        };
        self.action_count += 1;
        self.text_inputs.apply_interaction(instance, state);
        self.last_action = "text_input_paste";
        self.last_event = "clipboard_paste";
        self.last_setting = "interaction.value";
        self.last_setting_value = "clipboard";
        self.state_label = "value=pasted";
        true
    }

    pub(in crate::visual) fn register_text_input_submit_for(
        &mut self,
        instance: &'static str,
    ) -> bool {
        if !self.text_input_focused_for(instance) {
            return false;
        }
        self.action_count += 1;
        self.text_inputs.submit(instance);
        self.last_action = "input_commit";
        self.last_event = "text_committed";
        self.last_setting = "interaction.value";
        self.last_setting_value = "keyboard";
        self.state_label = "value=typed";
        true
    }

    pub(in crate::visual) fn text_input_value(&self) -> &str {
        self.text_input_value_for(
            super::super::text_input_screen_state::DEFAULT_TEXT_INPUT_INSTANCE,
        )
    }

    pub(in crate::visual) fn text_input_value_for(&self, instance: &'static str) -> &str {
        self.text_inputs.value(instance)
    }

    #[cfg(test)]
    pub(in crate::visual) fn text_input_focused(&self) -> bool {
        self.text_input_focused_for(
            super::super::text_input_screen_state::DEFAULT_TEXT_INPUT_INSTANCE,
        )
    }

    pub(in crate::visual) fn text_input_focused_for(&self, instance: &'static str) -> bool {
        self.text_inputs.focused(instance)
    }

    pub(in crate::visual) fn text_input_uses_live_value_for(&self, instance: &'static str) -> bool {
        self.text_inputs.uses_live_value(instance)
    }

    pub(super) fn apply_text_input_value(
        &mut self,
        instance: &'static str,
        next: &str,
        action: &'static str,
    ) {
        self.action_count += 1;
        self.text_inputs.apply_value(instance, next);
        self.last_action = action;
        self.last_event = "text_input_changed";
        self.last_setting = "interaction.value";
        self.last_setting_value = "keyboard";
        self.state_label = "value=typing";
    }

    pub(super) fn register_text_input_readonly_block(&mut self) {
        self.action_count += 1;
        self.last_action = "text_input_readonly_blocked";
        self.last_event = "text_input_readonly_ignored";
        self.last_setting = "readonly";
        self.last_setting_value = "true";
        self.state_label = "readonly=true";
    }

    pub(super) fn apply_core_text_input_value(
        &self,
        instance: &'static str,
        next: &str,
        readonly: bool,
    ) -> Option<String> {
        let mut input = Input::new("Storybook text input")
            .value(self.text_input_value_for(instance))
            .readonly(readonly);
        let action = UiAction::input_value(input.state_id().clone(), next);
        let result = input.apply_action(&action);
        result.handled.then_some(result.after.value)
    }
}
