use super::{
    ComponentAction, FOCUS_RETURN_TARGET, Modal, ModalOverlay, ModalParentInteraction,
    OVERLAY_FOCUS_RETURN_TARGET, StorybookScreenState, UiAction, UiActionResult, UiTree,
};

impl StorybookScreenState {
    pub(in crate::visual) fn register_modal_escape_close(&mut self) -> bool {
        if !self.modal_open {
            return false;
        }
        self.register_modal_escape_result(modal_escape_result())
    }

    pub(super) fn register_modal_escape_result(&mut self, result: UiActionResult) -> bool {
        if !result.handled || result.after.open {
            return false;
        }
        self.modal_open = false;
        self.action_count += 1;
        self.last_action = "modal_escape";
        self.last_event = "modal_closed";
        self.last_setting = "interaction.open";
        self.last_setting_value = "false";
        self.state_label = "open=false";
        true
    }

    pub(in crate::visual) fn register_modal_focus_trap(&mut self) -> bool {
        if !self.modal_open {
            return false;
        }
        self.register_modal_focus_trap_with(modal_focus_trap_enabled())
    }

    pub(super) fn register_modal_focus_trap_with(&mut self, enabled: bool) -> bool {
        if !enabled {
            return false;
        }
        self.action_count += 1;
        self.button_focused = true;
        self.last_action = "modal_focus_trap";
        self.last_event = "modal_focused";
        self.last_setting = "modal.focus_trap";
        self.last_setting_value = "true";
        self.state_label = "focus=trapped";
        true
    }

    pub(in crate::visual) fn register_modal_keyboard_escape(&mut self) -> bool {
        if !self.modal_open {
            return false;
        }
        if !self.button_focused {
            self.last_action = "modal_keyboard_without_focus";
            self.last_event = "modal_keyboard_ignored";
            self.state_label = "focused=false";
            return false;
        }
        self.register_modal_escape_close()
    }

    pub(in crate::visual) fn register_modal_overlay_backdrop_close(&mut self) {
        self.register_modal_overlay_backdrop_result(modal_overlay_backdrop_result(true));
    }

    pub(super) fn register_modal_overlay_backdrop_result(&mut self, result: UiActionResult) {
        if !result.handled || result.after.open {
            return;
        }
        self.action_count += 1;
        self.last_action = "overlay_close";
        self.last_event = "overlay_closed";
        self.last_setting = "interaction.open";
        self.last_setting_value = "false";
        self.state_label = "open=false";
    }

    pub(in crate::visual) fn register_modal_overlay_hover(&mut self) {
        self.register_modal_overlay_hover_result(modal_overlay_hover_result());
    }

    pub(in crate::visual) fn register_modal_overlay_keyboard_escape(&mut self) {
        if !self.button_focused {
            self.last_action = "modal_overlay_keyboard_without_focus";
            self.last_event = "modal_overlay_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.register_modal_overlay_escape_result(modal_overlay_escape_result());
    }

    pub(super) fn register_modal_overlay_escape_result(&mut self, result: UiActionResult) {
        if !result.handled || result.after.open {
            return;
        }
        self.action_count += 1;
        self.last_action = "modal_overlay_escape";
        self.last_event = "modal_overlay_closed";
        self.last_setting = "modal_overlay.escape_dismiss";
        self.last_setting_value = "true";
        self.state_label = "open=false";
    }
}

pub(super) fn modal_escape_result() -> katana_ui_core::interaction::UiActionResult {
    let mut modal = modal_fixture();
    let target = modal.state_id().clone();
    modal.apply_action(&UiAction::modal_escape(target))
}

pub(super) fn modal_focus_trap_enabled() -> bool {
    let tree = UiTree::new(modal_fixture());
    tree.root().props().modal.focus_trap
}

pub(super) fn modal_fixture() -> Modal {
    Modal::new("Modal")
        .open(true)
        .native_window_mode(true)
        .title("Preferences")
        .panel_size("medium")
        .footer("Cancel / Save")
        .parent_interaction(ModalParentInteraction::Block)
        .escape_dismiss(true)
        .focus_return(FOCUS_RETURN_TARGET)
}

pub(super) fn modal_overlay_backdrop_result(
    outside_click_dismiss: bool,
) -> katana_ui_core::interaction::UiActionResult {
    let mut overlay = modal_overlay_fixture().outside_click_dismiss(outside_click_dismiss);
    let target = overlay.state_id().clone();
    overlay.apply_action(&UiAction::modal_backdrop_click(target))
}

pub(super) fn modal_overlay_escape_result() -> katana_ui_core::interaction::UiActionResult {
    let mut overlay = modal_overlay_fixture().escape_dismiss(true);
    let target = overlay.state_id().clone();
    overlay.apply_action(&UiAction::modal_escape(target))
}

pub(super) fn modal_overlay_hover_result() -> katana_ui_core::interaction::UiActionResult {
    let mut overlay = modal_overlay_fixture();
    let target = overlay.state_id().clone();
    overlay.apply_action(&UiAction::hover(target, true))
}

pub(super) fn modal_overlay_focus_result() -> katana_ui_core::interaction::UiActionResult {
    let mut overlay = modal_overlay_fixture();
    let target = overlay.state_id().clone();
    overlay.apply_action(&UiAction::focus(target))
}

pub(super) fn modal_overlay_fixture() -> ModalOverlay {
    ModalOverlay::new("Overlay")
        .open(true)
        .backdrop("dim")
        .focus_trap(true)
        .focus_return(OVERLAY_FOCUS_RETURN_TARGET)
        .dismiss_policy("outside")
        .placement(katana_ui_core::render_model::UiModalPlacement::Center)
}
