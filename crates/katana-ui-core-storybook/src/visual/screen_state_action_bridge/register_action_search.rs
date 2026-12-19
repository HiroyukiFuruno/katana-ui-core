use super::{
    SearchBoxScreenAction, SearchControlScreenAction, SegmentedToggleScreenAction,
    SelectionScreenAction, StorybookScreenState,
};

impl StorybookScreenState {
    pub(in crate::visual) fn register_list_keyboard_next(&mut self) {
        if !self.button_focused {
            self.last_action = "list_keyboard_without_focus";
            self.last_event = "list_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.list.keyboard_next();
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_selection_action(&mut self, action: SelectionScreenAction) {
        if matches!(
            action,
            SelectionScreenAction::ComboKeyboardSelect
                | SelectionScreenAction::SelectKeyboardSelect
        ) && !self.button_focused
        {
            self.last_action = "selection_keyboard_without_focus";
            self.last_event = "selection_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.selection.apply(action);
        if matches!(
            action,
            SelectionScreenAction::ComboFocus
                | SelectionScreenAction::SelectFocus
                | SelectionScreenAction::SelectionListFocus
        ) {
            self.button_focused = true;
        }
        if matches!(
            action,
            SelectionScreenAction::ComboHover
                | SelectionScreenAction::SelectHover
                | SelectionScreenAction::SelectionListHover
        ) {
            self.preview_hovered = true;
        }
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_search_box_action(&mut self, action: SearchBoxScreenAction) {
        if action == SearchBoxScreenAction::KeyboardSubmit && !self.button_focused {
            self.last_action = "search_keyboard_without_focus";
            self.last_event = "search_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.search_box.apply(action);
        if action == SearchBoxScreenAction::Focus {
            self.button_focused = true;
        }
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_search_control_action(
        &mut self,
        action: SearchControlScreenAction,
    ) {
        if action == SearchControlScreenAction::KeyboardNext && !self.button_focused {
            self.last_action = "search_control_keyboard_without_focus";
            self.last_event = "search_control_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.search_control.apply(action);
        if action == SearchControlScreenAction::Focus {
            self.button_focused = true;
        }
        if action == SearchControlScreenAction::Hover {
            self.preview_hovered = true;
        }
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn register_segmented_toggle_action(
        &mut self,
        action: SegmentedToggleScreenAction,
    ) {
        if action == SegmentedToggleScreenAction::KeyboardSelect && !self.button_focused {
            self.last_action = "segment_keyboard_without_focus";
            self.last_event = "segment_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.segmented_toggle.apply(action);
        if action == SegmentedToggleScreenAction::Focus {
            self.button_focused = true;
        }
        if action == SegmentedToggleScreenAction::Hover {
            self.preview_hovered = true;
        }
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }
}
