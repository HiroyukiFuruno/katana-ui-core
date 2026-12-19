use super::{StorybookScreenState, TextAreaAction, TextAreaInputKey};

impl StorybookScreenState {
    pub(in crate::visual) fn register_text_area_focus_for(
        &mut self,
        instance: &'static str,
        readonly: bool,
        disabled: bool,
    ) {
        self.action_count += 1;
        {
            let runtime = self.text_area_runtime_mut_for(instance);
            runtime.focused = true;
            runtime.uses_live_value = true;
            runtime.caret_visible = true;
            runtime.readonly = readonly;
            runtime.disabled = disabled;
        }
        self.last_action = "text_area_focus";
        self.last_event = "text_area_focused";
        self.last_setting = "text_area.value";
        self.last_setting_value = "focus";
        self.state_label = if disabled {
            "focused=true disabled=true"
        } else if readonly {
            "focused=true readonly=true"
        } else {
            "focused=true"
        };
    }

    pub(in crate::visual) fn register_text_area_key_for(
        &mut self,
        instance: &'static str,
        key: TextAreaInputKey,
    ) -> bool {
        if !self.text_area_focused_for(instance) {
            return false;
        }
        let handled = match key {
            TextAreaInputKey::Character(value) => {
                self.register_text_area_character_for(instance, value)
            }
            TextAreaInputKey::Backspace => self.register_text_area_backspace_for(instance),
            TextAreaInputKey::Newline => self.register_text_area_newline_for(instance),
            TextAreaInputKey::Submit => self.register_text_area_submit_for(instance),
        };
        if handled {
            return true;
        }
        debug_assert!(
            self.text_area_readonly_for(instance) || self.text_area_disabled_for(instance),
            "focused editable text-area actions must be handled by KUC"
        );
        self.register_text_area_mutation_block_for(instance);
        true
    }

    pub(in crate::visual) fn show_text_area_caret_for(&mut self, instance: &'static str) -> bool {
        self.set_text_area_caret_visibility_for(instance, true)
    }

    pub(in crate::visual) fn register_text_area_icon_button(&mut self) {
        self.action_count += 1;
        self.last_action = "text_area_icon_button";
        self.last_event = "text_area_icon_button_clicked";
        self.last_setting = "text_area.trailing_icon_buttons.action";
        self.last_setting_value = "text_area.trailing_icon";
        self.state_label = "icon_button=clicked";
    }

    pub(super) fn register_text_area_character_for(
        &mut self,
        instance: &'static str,
        value: char,
    ) -> bool {
        let outcome =
            self.apply_core_text_area_action_for(instance, TextAreaAction::Type(value.to_string()));
        if !outcome.handled {
            return false;
        }
        self.sync_text_area_runtime_for(instance, outcome);
        self.apply_text_area_value_for(
            instance,
            "text_area_type",
            "text_area_changed",
            "value=typing",
        );
        true
    }

    pub(super) fn register_text_area_backspace_for(&mut self, instance: &'static str) -> bool {
        let outcome =
            self.apply_core_text_area_action_for(instance, TextAreaAction::DeleteBackward);
        if !outcome.handled {
            return false;
        }
        self.sync_text_area_runtime_for(instance, outcome);
        self.apply_text_area_value_for(
            instance,
            "text_area_delete_backward",
            "text_area_changed",
            "value=typing",
        );
        true
    }

    pub(super) fn register_text_area_newline_for(&mut self, instance: &'static str) -> bool {
        let outcome = self.apply_core_text_area_action_for(instance, TextAreaAction::InsertNewline);
        if !outcome.handled {
            return false;
        }
        self.sync_text_area_runtime_for(instance, outcome);
        self.apply_text_area_value_for(
            instance,
            "text_area_newline",
            "text_area_changed",
            "newline=inserted",
        );
        true
    }

    pub(super) fn register_text_area_submit_for(&mut self, instance: &'static str) -> bool {
        let outcome = self.apply_core_text_area_action_for(instance, TextAreaAction::Submit);
        debug_assert!(
            outcome.handled,
            "focused text-area submit must be handled by KUC"
        );
        self.sync_text_area_runtime_for(instance, outcome);
        self.apply_text_area_value_for(
            instance,
            "text_area_submit",
            "text_area_submitted",
            "value=typed",
        );
        true
    }

    pub(in crate::visual) fn register_text_area_mutation_block_for(
        &mut self,
        instance: &'static str,
    ) {
        self.action_count += 1;
        if self.text_area_disabled_for(instance) {
            self.last_action = "text_area_disabled_blocked";
            self.last_event = "text_area_disabled_ignored";
            self.last_setting = "text_area.disabled";
            self.last_setting_value = "true";
            self.state_label = "disabled=true";
            return;
        }
        self.last_action = "text_area_readonly_blocked";
        self.last_event = "text_area_readonly_ignored";
        self.last_setting = "text_area.readonly";
        self.last_setting_value = "true";
        self.state_label = "readonly=true";
    }
}
