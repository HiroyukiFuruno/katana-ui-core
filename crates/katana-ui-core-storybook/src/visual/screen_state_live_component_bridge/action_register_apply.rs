use super::{
    DragAndDropAction, DynamicArrayEditorAction, DynamicArrayUpdate, ScrollAreaStoryAction,
    ScrollAreaStoryUpdate, SplitPaneStoryAction, SplitPaneStoryUpdate, StorybookScreenState,
    ThemeTokensStoryAction,
};

impl StorybookScreenState {
    pub(in crate::visual) fn register_dynamic_array_editor_action(
        &mut self,
        action: DynamicArrayEditorAction,
    ) {
        if action == DynamicArrayEditorAction::KeyboardEdit && !self.button_focused {
            self.last_action = "array_keyboard_without_focus";
            self.last_event = "array_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.live.dynamic_array_editor.apply_action(action);
        if action == DynamicArrayEditorAction::Focus {
            self.button_focused = true;
        }
        if action == DynamicArrayEditorAction::Hover {
            self.preview_hovered = true;
        }
        self.apply_dynamic_array_editor_update(update);
        self.last_setting = "array.items";
        self.last_setting_value = self.live.dynamic_array_editor.callback_event();
    }

    pub(in crate::visual) fn register_drag_and_drop_action(&mut self, action: DragAndDropAction) {
        self.action_count += 1;
        let update = self.live.drag_and_drop.apply_action(action);
        self.apply_drag_and_drop_update(update);
        self.last_setting = "drag.session";
        self.last_setting_value = self.state_label;
    }

    pub(in crate::visual) fn register_scroll_area_action(&mut self, action: ScrollAreaStoryAction) {
        if action == ScrollAreaStoryAction::Keyboard && !self.button_focused {
            self.last_action = "scroll_area_keyboard_without_focus";
            self.last_event = "scroll_area_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.live.scroll_area.apply_action(action);
        if action == ScrollAreaStoryAction::Focus {
            self.button_focused = true;
        }
        if action == ScrollAreaStoryAction::Hover {
            self.preview_hovered = true;
        }
        self.apply_scroll_area_update(update);
        self.last_setting = "scroll_area.interaction";
        self.last_setting_value = self.live.scroll_area.callback();
    }

    pub(in crate::visual) fn register_split_pane_action(&mut self, action: SplitPaneStoryAction) {
        if action == SplitPaneStoryAction::Keyboard && !self.button_focused {
            self.last_action = "split_pane_keyboard_without_focus";
            self.last_event = "split_pane_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.live.split_pane.apply_action(action);
        if action == SplitPaneStoryAction::Focus {
            self.button_focused = true;
        }
        if action == SplitPaneStoryAction::Hover {
            self.preview_hovered = true;
        }
        self.apply_split_pane_update(update);
        self.last_setting = "split_pane.interaction";
        self.last_setting_value = self.live.split_pane.callback();
    }

    pub(in crate::visual) fn register_theme_tokens_action(
        &mut self,
        action: ThemeTokensStoryAction,
    ) {
        if action == ThemeTokensStoryAction::Keyboard && !self.button_focused {
            self.last_action = "theme_token_keyboard_without_focus";
            self.last_event = "theme_token_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.live.theme_tokens.apply_action(action);
        if action == ThemeTokensStoryAction::Focus {
            self.button_focused = true;
        }
        if action == ThemeTokensStoryAction::Hover {
            self.preview_hovered = true;
        }
        self.apply_theme_tokens_update(update);
        self.last_setting = "theme_tokens.interaction";
        self.last_setting_value = self.live.theme_tokens.callback();
    }

    pub(in crate::visual) fn apply_dynamic_array_editor_update(
        &mut self,
        update: DynamicArrayUpdate,
    ) {
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn apply_scroll_area_update(&mut self, update: ScrollAreaStoryUpdate) {
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn apply_split_pane_update(&mut self, update: SplitPaneStoryUpdate) {
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }
}
