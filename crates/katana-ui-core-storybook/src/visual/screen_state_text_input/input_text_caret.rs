use super::{
    ComponentAction, Input, StorybookScreenState, StorybookUiOptionContract,
    TEXT_INPUT_CARET_BLINK_FRAMES, UiAction,
};

impl StorybookScreenState {
    pub(in crate::visual) fn register_text_input_icon_button(&mut self) {
        self.action_count += 1;
        self.last_action = "text_input_icon_button";
        self.last_event = "text_input_icon_button_clicked";
        self.last_setting = "text_entry.trailing_icon_buttons.action";
        self.last_setting_value = "input.trailing_icon";
        self.state_label = "icon_button=clicked";
    }

    pub(in crate::visual) fn register_text_input_clear_action_for(
        &mut self,
        instance: &'static str,
        initial_value: &str,
        readonly: bool,
    ) {
        self.text_inputs.focus(instance, initial_value, readonly);
        let Some(value) = self.apply_core_text_input_clear_value(instance, readonly) else {
            self.register_text_input_readonly_block();
            return;
        };
        self.action_count += 1;
        self.text_inputs.apply_value(instance, value.as_str());
        self.last_action = "text_input_clear_action";
        self.last_event = "text_input_changed";
        self.last_setting = "text_entry.clear_action";
        self.last_setting_value = "cleared";
        self.state_label = "value=cleared";
    }

    #[cfg(test)]
    pub(in crate::visual) fn text_input_caret_visible(&self) -> bool {
        self.text_input_caret_visible_for(
            super::super::text_input_screen_state::DEFAULT_TEXT_INPUT_INSTANCE,
        )
    }

    pub(in crate::visual) fn text_input_caret_visible_for(&self, instance: &'static str) -> bool {
        self.text_inputs.caret_visible(instance)
    }

    pub(in crate::visual) fn show_text_input_caret_for(&mut self, instance: &'static str) -> bool {
        self.set_text_input_caret_visibility_for(instance, true)
    }

    #[cfg(test)]
    pub(in crate::visual) fn update_text_input_caret_visibility(
        &mut self,
        elapsed_frames: usize,
    ) -> bool {
        self.update_text_input_caret_visibility_for(
            super::super::text_input_screen_state::DEFAULT_TEXT_INPUT_INSTANCE,
            elapsed_frames,
        )
    }

    pub(in crate::visual) fn update_text_input_caret_visibility_for(
        &mut self,
        instance: &'static str,
        elapsed_frames: usize,
    ) -> bool {
        if !self.text_input_focused_for(instance) {
            return self.set_text_input_caret_visibility_for(instance, false);
        }
        let blink_index = elapsed_frames / TEXT_INPUT_CARET_BLINK_FRAMES;
        self.set_text_input_caret_visibility_for(instance, blink_index.is_multiple_of(2))
    }

    pub(super) fn apply_core_text_input_clear_value(
        &self,
        instance: &'static str,
        readonly: bool,
    ) -> Option<String> {
        let mut input = Input::new("Storybook text input")
            .value(self.text_input_value_for(instance))
            .readonly(readonly);
        let action = UiAction::clear_value(input.state_id().clone());
        let result = input.apply_action(&action);
        result.handled.then_some(result.after.value)
    }

    pub(in crate::visual) fn apply_text_input_contract_option_for(
        &mut self,
        instance: &'static str,
        option: StorybookUiOptionContract,
    ) {
        if option.setting == "interaction.value" {
            self.text_inputs.apply_value(instance, option.after);
        }
    }

    pub(super) fn set_text_input_caret_visibility_for(
        &mut self,
        instance: &'static str,
        visible: bool,
    ) -> bool {
        self.text_inputs.set_caret_visibility(instance, visible)
    }
}
