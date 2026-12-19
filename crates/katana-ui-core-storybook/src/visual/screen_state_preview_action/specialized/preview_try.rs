use super::StorybookScreenState;

impl StorybookScreenState {
    pub(in super::super) fn try_preview_overlays(&mut self, page: &str) -> bool {
        match page {
            "menu-button" => {
                self.register_menu_button_open();
            }
            "modal-overlay" => {
                self.register_modal_overlay_backdrop_close();
            }
            "notification-toast" => {
                self.register_notification_toast_dismiss();
            }
            "popover" => {
                self.register_popover_open();
            }
            "hover-card" => {
                self.register_hover_card_open();
            }
            "hover-card-hover" => {
                self.register_hover_card_hover();
            }
            "hover-card-focus" => {
                self.register_hover_card_focus();
            }
            "hover-card-inner-focus" => {
                self.register_hover_card_inner_focus_keep_open();
            }
            _ => return false,
        }
        true
    }

    pub(in super::super) fn try_preview_feedback(&mut self, page: &str) -> bool {
        match page {
            "shortcut-combo" => {
                self.register_shortcut_combo_preview();
            }
            "shortcut-cheatsheet" => {
                self.register_shortcut_cheatsheet_preview();
            }
            "skeleton-cluster" => {
                self.register_skeleton_cluster_preview();
            }
            "motion" => {
                self.register_motion_preview();
            }
            "window-control-button-group" => {
                self.register_window_control_press();
            }
            "startup-state-panel" => {
                self.register_startup_state_error();
            }
            "attachment-chip" => {
                self.register_attachment_chip_error();
            }
            "chip-group" => {
                self.register_chip_group_overflow();
            }
            "empty-state" => {
                self.register_empty_state_primary_action();
            }
            "empty-state-hover" => {
                self.register_empty_state_hover();
            }
            "empty-state-focus" => {
                self.register_empty_state_focus();
            }
            "empty-state-keyboard" => {
                self.register_empty_state_focus();
                self.register_empty_state_keyboard_action();
            }
            _ => return false,
        }
        true
    }
}
