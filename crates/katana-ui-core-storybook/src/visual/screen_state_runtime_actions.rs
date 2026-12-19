use super::StorybookScreenState;

impl StorybookScreenState {
    pub(in crate::visual) fn register_chip_group_overflow(&mut self) {
        self.action_count += 1;
        let update = self.live.runtime_structured.chip_group.preview_overflow();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_chip_group_focus(&mut self) {
        self.action_count += 1;
        self.button_focused = true;
        let update = self.live.runtime_structured.chip_group.focus();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_chip_group_hover(&mut self) {
        self.action_count += 1;
        self.preview_hovered = true;
        let update = self.live.runtime_structured.chip_group.hover();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_chip_group_keyboard_dismiss(&mut self) {
        if !self.button_focused {
            self.last_action = "chip_group_keyboard_without_focus";
            self.last_event = "chip_group_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.live.runtime_structured.chip_group.keyboard_dismiss();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }
}

impl StorybookScreenState {
    pub(in crate::visual) fn register_attachment_chip_error(&mut self) {
        self.action_count += 1;
        let update = self.live.runtime_structured.attachment_chip.preview_error();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_attachment_chip_focus(&mut self) {
        self.action_count += 1;
        self.button_focused = true;
        let update = self.live.runtime_structured.attachment_chip.focus();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_attachment_chip_hover(&mut self) {
        self.action_count += 1;
        self.preview_hovered = true;
        let update = self.live.runtime_structured.attachment_chip.hover();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_attachment_chip_keyboard_retry(&mut self) {
        if !self.button_focused {
            self.last_action = "attachment_keyboard_without_focus";
            self.last_event = "attachment_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self
            .live
            .runtime_structured
            .attachment_chip
            .keyboard_retry();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }
}

impl StorybookScreenState {
    pub(in crate::visual) fn register_startup_state_error(&mut self) {
        self.action_count += 1;
        let update = self.live.runtime_structured.startup_state.preview_error();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_startup_state_focus(&mut self) {
        self.action_count += 1;
        self.button_focused = true;
        let update = self.live.runtime_structured.startup_state.focus();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_startup_state_hover(&mut self) {
        self.action_count += 1;
        self.preview_hovered = true;
        let update = self.live.runtime_structured.startup_state.hover();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_startup_state_keyboard_retry(&mut self) {
        if !self.button_focused {
            self.last_action = "startup_state_keyboard_without_focus";
            self.last_event = "startup_state_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.live.runtime_structured.startup_state.keyboard_retry();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }
}

#[cfg(test)]
#[path = "screen_state_runtime_actions/tests.rs"]
mod tests;

#[path = "screen_state_runtime_actions/screen_state_storybook.rs"]
mod screen_state_storybook;
