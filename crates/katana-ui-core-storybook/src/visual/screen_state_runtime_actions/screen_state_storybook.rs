use super::StorybookScreenState;

impl StorybookScreenState {
    pub(in crate::visual) fn register_window_control_press(&mut self) {
        self.action_count += 1;
        let update = self.live.runtime_structured.window_control.press_close();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_window_control_focus(&mut self) {
        self.action_count += 1;
        self.button_focused = true;
        let update = self.live.runtime_structured.window_control.focus();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_window_control_hover(&mut self) {
        self.action_count += 1;
        self.preview_hovered = true;
        let update = self.live.runtime_structured.window_control.hover();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_window_control_keyboard_restore(&mut self) {
        if !self.button_focused {
            self.last_action = "window_control_keyboard_without_focus";
            self.last_event = "window_control_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self
            .live
            .runtime_structured
            .window_control
            .keyboard_restore();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }
}

impl StorybookScreenState {
    pub(in crate::visual) fn register_motion_preview(&mut self) {
        self.action_count += 1;
        let update = self.live.runtime_structured.motion.preview_reduce();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_motion_focus(&mut self) {
        self.action_count += 1;
        self.button_focused = true;
        let update = self.live.runtime_structured.motion.focus();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_motion_hover(&mut self) {
        self.action_count += 1;
        self.preview_hovered = true;
        let update = self.live.runtime_structured.motion.hover();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_motion_keyboard_tick(&mut self) {
        if !self.button_focused {
            self.last_action = "motion_keyboard_without_focus";
            self.last_event = "motion_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.live.runtime_structured.motion.keyboard_tick();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }
}

impl StorybookScreenState {
    pub(in crate::visual) fn register_skeleton_cluster_preview(&mut self) {
        self.action_count += 1;
        let update = self.live.runtime_structured.skeleton_cluster.preview_card();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_skeleton_cluster_focus(&mut self) {
        self.action_count += 1;
        self.button_focused = true;
        let update = self.live.runtime_structured.skeleton_cluster.focus();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_skeleton_cluster_hover(&mut self) {
        self.action_count += 1;
        self.preview_hovered = true;
        let update = self.live.runtime_structured.skeleton_cluster.hover();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_skeleton_cluster_keyboard_reduce_motion(&mut self) {
        if !self.button_focused {
            self.last_action = "skeleton_cluster_keyboard_without_focus";
            self.last_event = "skeleton_cluster_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self
            .live
            .runtime_structured
            .skeleton_cluster
            .keyboard_reduce_motion();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }
}
