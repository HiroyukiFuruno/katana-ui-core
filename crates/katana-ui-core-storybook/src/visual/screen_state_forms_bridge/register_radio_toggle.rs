use super::{
    ComponentAction, StorybookScreenState, Toggle, UiAction, apply_binary_choice_focus,
    apply_radio_selected_index_state, apply_radio_selected_state, radio_state_label,
};

impl StorybookScreenState {
    pub(in crate::visual) fn register_radio_state_read(&mut self) {
        self.action_count += 1;
        self.last_action = "radio_state_read";
        self.last_event = "selected_read";
        self.state_label = radio_state_label(self.radio_state.checked, self.radio_state.checked);
    }

    pub(in crate::visual) fn register_radio_select(&mut self) {
        self.register_radio_select_index(0);
    }

    pub(in crate::visual) fn register_radio_select_index(&mut self, selected_index: usize) {
        self.action_count += 1;
        let before = self.radio_state.checked;
        self.radio_state = apply_radio_selected_index_state(&self.radio_state, selected_index);
        self.last_action = "radio_select";
        self.last_event = "radio_selected";
        self.state_label = radio_state_label(before, self.radio_state.checked);
    }

    pub(in crate::visual) fn register_radio_reset(&mut self) {
        self.action_count += 1;
        let before = self.radio_state.checked;
        self.radio_state = apply_radio_selected_state(&self.radio_state, false);
        self.last_action = "radio_reset";
        self.last_event = "radio_selected";
        self.state_label = radio_state_label(before, self.radio_state.checked);
    }

    pub(in crate::visual) fn register_radio_focus(&mut self) {
        if self.radio_state.disabled {
            self.last_action = "radio_focus_blocked";
            self.last_event = "radio_focus_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        self.radio_state = apply_binary_choice_focus(&self.radio_state);
        self.last_action = "radio_focus";
        self.last_event = "radio_focused";
        self.state_label = "focused=true";
    }

    pub(in crate::visual) fn register_radio_keyboard_select(&mut self) {
        if self.radio_state.disabled {
            self.last_action = "radio_keyboard_blocked";
            self.last_event = "radio_keyboard_ignored";
            self.state_label = "keyboard=false";
            return;
        }
        if !self.radio_state.interaction.focused {
            self.last_action = "radio_keyboard_without_focus";
            self.last_event = "radio_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.register_radio_select();
        self.last_action = "radio_keyboard_select";
    }

    pub(in crate::visual) fn register_toggle_focus(&mut self, disabled: bool) {
        if disabled {
            self.last_action = "toggle_focus_blocked";
            self.last_event = "toggle_focus_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        self.button_focused = true;
        self.last_action = "toggle_focus";
        self.last_event = "toggle_focused";
        self.state_label = "focused=true";
    }

    pub(in crate::visual) fn register_toggle_change(&mut self) {
        self.register_toggle_checked_change("toggle_change");
    }

    pub(in crate::visual) fn register_toggle_keyboard_toggle(&mut self, disabled: bool) {
        if disabled {
            self.last_action = "toggle_keyboard_blocked";
            self.last_event = "toggle_keyboard_ignored";
            self.state_label = "keyboard=false";
            return;
        }
        if !self.button_focused {
            self.last_action = "toggle_keyboard_without_focus";
            self.last_event = "toggle_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.register_toggle_checked_change("toggle_keyboard_toggle");
    }

    pub(super) fn register_toggle_checked_change(&mut self, story_action: &'static str) {
        let next = !self.toggle_checked;
        let mut toggle = Toggle::new("Markdown Linter").checked(self.toggle_checked);
        let result =
            toggle.apply_action(&UiAction::toggle_checked(toggle.state_id().clone(), next));
        debug_assert!(result.handled);
        self.toggle_checked = result.after.has_selection;
        self.toggle_checked_overridden = true;
        self.action_count += 1;
        self.last_action = story_action;
        self.last_event = "toggle_changed";
        self.state_label = toggle_checked_label(self.toggle_checked);
    }

    pub(in crate::visual) fn register_slide_focus(&mut self) {
        self.action_count += 1;
        self.button_focused = true;
        self.last_action = "slide_focus";
        self.last_event = "slide_focused";
        self.state_label = "focused=true";
    }

    pub(in crate::visual) fn register_slide_drag(&mut self) {
        self.action_count += 1;
        self.last_action = "slide_drag";
        self.last_event = "slide_changed";
        self.state_label = "value=64";
    }

    pub(in crate::visual) fn register_slide_keyboard_increment(&mut self) {
        if !self.button_focused {
            self.last_action = "slide_keyboard_without_focus";
            self.last_event = "slide_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        self.last_action = "slide_keyboard_increment";
        self.last_event = "slide_changed";
        self.state_label = "value=64";
    }

    pub(in super::super) const fn is_radio_selected(&self) -> bool {
        self.radio_state.checked
    }

    pub(in super::super) const fn is_radio_disabled(&self) -> bool {
        self.radio_state.disabled
    }

    pub(in super::super) const fn radio_selected_index(&self) -> usize {
        self.radio_state.interaction.selected_index
    }
}

pub(super) const fn toggle_checked_label(checked: bool) -> &'static str {
    if checked {
        "checked=true"
    } else {
        "checked=false"
    }
}
