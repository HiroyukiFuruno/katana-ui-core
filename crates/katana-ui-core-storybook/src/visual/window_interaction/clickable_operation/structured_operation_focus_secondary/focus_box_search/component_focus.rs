use super::{
    SegmentedToggleScreenAction, SelectionScreenAction, StorybookWindowState, preview_detail,
};

pub(crate) struct ComponentFocus;

impl ComponentFocus {
    pub(crate) fn focus_segmented_toggle(
        state: &mut StorybookWindowState,
        x: usize,
        y: usize,
    ) -> bool {
        if !preview_detail::component_action_hit_rect("segmented-toggle").contains(x, y) {
            return false;
        }
        state
            .screen_state
            .register_segmented_toggle_action(SegmentedToggleScreenAction::Focus);
        true
    }

    pub(crate) fn focus_shortcut_combo(
        state: &mut StorybookWindowState,
        x: usize,
        y: usize,
    ) -> bool {
        if !preview_detail::component_action_hit_rect("shortcut-combo").contains(x, y) {
            return false;
        }
        state.screen_state.register_shortcut_combo_focus();
        true
    }

    pub(crate) fn focus_shortcut_cheatsheet(
        state: &mut StorybookWindowState,
        x: usize,
        y: usize,
    ) -> bool {
        if !preview_detail::component_action_hit_rect("shortcut-cheatsheet").contains(x, y) {
            return false;
        }
        state.screen_state.register_shortcut_cheatsheet_focus();
        true
    }

    pub(crate) fn focus_skeleton_cluster(
        state: &mut StorybookWindowState,
        x: usize,
        y: usize,
    ) -> bool {
        if !preview_detail::component_action_hit_rect("skeleton-cluster").contains(x, y) {
            return false;
        }
        state.screen_state.register_skeleton_cluster_focus();
        true
    }

    pub(crate) fn focus_motion(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
        if !preview_detail::component_action_hit_rect("motion").contains(x, y) {
            return false;
        }
        state.screen_state.register_motion_focus();
        true
    }

    pub(crate) fn focus_window_control(
        state: &mut StorybookWindowState,
        x: usize,
        y: usize,
    ) -> bool {
        if !preview_detail::component_action_hit_rect("window-control-button-group").contains(x, y)
        {
            return false;
        }
        state.screen_state.register_window_control_focus();
        true
    }

    pub(crate) fn focus_startup_state(
        state: &mut StorybookWindowState,
        x: usize,
        y: usize,
    ) -> bool {
        if !preview_detail::component_action_hit_rect("startup-state-panel").contains(x, y) {
            return false;
        }
        state.screen_state.register_startup_state_focus();
        true
    }

    pub(crate) fn focus_attachment_chip(
        state: &mut StorybookWindowState,
        x: usize,
        y: usize,
    ) -> bool {
        if !preview_detail::component_action_hit_rect("attachment-chip").contains(x, y) {
            return false;
        }
        state.screen_state.register_attachment_chip_focus();
        true
    }

    pub(crate) fn focus_chip_group(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
        if !preview_detail::component_action_hit_rect("chip-group").contains(x, y) {
            return false;
        }
        state.screen_state.register_chip_group_focus();
        true
    }

    pub(crate) fn focus_select_box(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
        if !preview_detail::component_action_hit_rect("select-box").contains(x, y) {
            return false;
        }
        state
            .screen_state
            .register_selection_action(SelectionScreenAction::SelectFocus);
        true
    }
}
