use super::{
    StorybookScreenState, UiActionResult, modal_overlay_backdrop_result, modal_overlay_focus_result,
};

impl StorybookScreenState {
    pub(super) fn register_modal_overlay_hover_result(&mut self, result: UiActionResult) {
        if !result.handled || !result.after.hovered {
            return;
        }
        if self.preview_hovered
            && self.last_action == "modal_overlay_hover"
            && self.last_event == "modal_overlay_hovered"
        {
            return;
        }
        self.action_count += 1;
        self.preview_hovered = true;
        self.last_action = "modal_overlay_hover";
        self.last_event = "modal_overlay_hovered";
        self.last_setting = "modal_overlay.hover";
        self.last_setting_value = "true";
        self.state_label = "hover=true";
    }

    pub(in crate::visual) fn register_modal_overlay_focus(&mut self) {
        self.register_modal_overlay_focus_result(modal_overlay_focus_result());
    }

    pub(super) fn register_modal_overlay_focus_result(&mut self, result: UiActionResult) {
        if !result.handled || !result.after.focused {
            return;
        }
        self.action_count += 1;
        self.button_focused = true;
        self.last_action = "modal_overlay_focus";
        self.last_event = "modal_overlay_focused";
        self.last_setting = "modal_overlay.focus_trap";
        self.last_setting_value = "true";
        self.state_label = "focus=trapped";
    }

    pub(in crate::visual) fn register_modal_overlay_context_block(&mut self) {
        self.register_modal_overlay_context_result(modal_overlay_backdrop_result(false));
    }

    pub(super) fn register_modal_overlay_context_result(&mut self, result: UiActionResult) {
        if result.handled || !result.after.open {
            return;
        }
        self.action_count += 1;
        self.last_action = "modal_overlay_context_block";
        self.last_event = "modal_overlay_context_ignored";
        self.last_setting = "modal_overlay.outside_click_dismiss";
        self.last_setting_value = "false";
        self.state_label = "interaction=blocked";
    }
}
