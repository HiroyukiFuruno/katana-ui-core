use super::{
    CollapsiblePanelStoryAction, SearchBoxScreenAction, SearchControlScreenAction,
    SegmentedToggleScreenAction, SelectionScreenAction, SideMenuScreenAction, StorybookScreenState,
    ThemeTokensStoryAction, VirtualizationStoryAction,
};

const PREVIEW_BREADCRUMB_TARGET: usize = 2;
const PREVIEW_SELECTION_ROW: usize = 2;

impl StorybookScreenState {
    pub(super) fn try_preview_basic(&mut self, page: &str) -> bool {
        match page {
            "checkbox" => {
                self.register_checkbox_toggle();
            }
            "radio" => {
                self.register_radio_select();
            }
            "toggle" => {
                self.register_toggle_change();
            }
            "progress-bar" => {
                self.register_progress_bar_change();
            }
            "search-box" => {
                self.register_search_box_action(SearchBoxScreenAction::Submit);
            }
            "search-control-strip" => {
                self.register_search_control_action(SearchControlScreenAction::Query);
            }
            "segmented-toggle" => {
                self.register_segmented_toggle_action(SegmentedToggleScreenAction::Select);
            }
            "selection-list" => {
                self.register_selection_action(SelectionScreenAction::SelectionListSelectRow(
                    PREVIEW_SELECTION_ROW,
                ));
            }
            _ => return false,
        }
        true
    }

    pub(super) fn try_preview_navigation(&mut self, page: &str) -> bool {
        match page {
            "tabs" => {
                self.register_tabs_preview_action();
            }
            "breadcrumb" => {
                self.register_breadcrumb_preview_action();
            }
            "breadcrumb-hover" => {
                self.register_breadcrumb_hover(PREVIEW_BREADCRUMB_TARGET);
            }
            "breadcrumb-focus" => {
                self.register_breadcrumb_focus(PREVIEW_BREADCRUMB_TARGET);
            }
            "breadcrumb-keyboard" => {
                self.register_breadcrumb_focus(0);
                self.register_breadcrumb_keyboard_next();
            }
            "list" => {
                self.register_list_select(1);
            }
            "tree-view-hover" => {
                self.register_tree_view_hover();
            }
            "tree-view-focus" => {
                self.register_tree_view_focus();
            }
            "tree-view-keyboard" => {
                self.register_tree_view_focus();
                self.register_tree_view_keyboard_select();
            }
            "tree-view-scroll" => {
                self.register_tree_view_scroll_retention();
            }
            "side-menu" => {
                self.register_side_menu_action(SideMenuScreenAction::Select(1));
            }
            _ => return false,
        }
        true
    }

    pub(super) fn try_preview_disclosure(&mut self, page: &str) -> bool {
        match page {
            "panel" => {
                self.action_count += 1;
                let update = self.panel.apply_preview_action();
                self.apply_panel_update(update);
            }
            "accordion" => {
                self.register_accordion_preview_toggle();
            }
            "accordion-hover" => {
                self.register_accordion_hover();
            }
            "accordion-focus" => {
                self.register_accordion_focus();
            }
            "accordion-keyboard" => {
                self.register_accordion_focus();
                self.register_accordion_keyboard_toggle();
            }
            "accordion-disabled" => {
                self.register_accordion_disabled_block();
            }
            "accordion-group" => {
                self.register_accordion_group_toggle();
            }
            "collapsible-panel" => {
                self.register_collapsible_panel_action(CollapsiblePanelStoryAction::Resize);
            }
            "virtualization" => {
                self.register_virtualization_action(VirtualizationStoryAction::Scroll);
            }
            _ => return false,
        }
        true
    }

    pub(super) fn try_preview_documents(&mut self, page: &str) -> bool {
        match page {
            "code-diff" => {
                self.register_code_diff_mode_switch();
            }
            "code-diff-hover" => {
                self.register_code_diff_hover();
            }
            "code-diff-focus" => {
                self.register_code_diff_focus();
            }
            "code-diff-keyboard" => {
                self.register_code_diff_focus();
                self.register_code_diff_keyboard_expand();
            }
            "code-diff-scroll-sync" => {
                self.register_code_diff_scroll_sync();
            }
            "theme-tokens-hover" => {
                self.register_theme_tokens_action(ThemeTokensStoryAction::Hover);
            }
            "theme-tokens-focus" => {
                self.register_theme_tokens_action(ThemeTokensStoryAction::Focus);
            }
            "theme-tokens-keyboard" => {
                self.register_theme_tokens_action(ThemeTokensStoryAction::Focus);
                self.register_theme_tokens_action(ThemeTokensStoryAction::Keyboard);
            }
            "theme-tokens-resize" => {
                self.register_theme_tokens_action(ThemeTokensStoryAction::Resize);
            }
            _ => return false,
        }
        true
    }

    pub(super) fn try_preview_overlays(&mut self, page: &str) -> bool {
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

    pub(super) fn try_preview_feedback(&mut self, page: &str) -> bool {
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
