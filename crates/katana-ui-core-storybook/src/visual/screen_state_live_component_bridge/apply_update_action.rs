use super::{
    ColorPickerAction, ColorPickerUpdate, CommandPaletteStoryAction, CommandPaletteUpdate,
    DiagnosticsListStoryAction, DiagnosticsListUpdate, DragAndDropUpdate, LayoutStoryAction,
    LayoutStoryUpdate, SettingsListStoryAction, SettingsListUpdate, StorybookScreenState,
};

impl StorybookScreenState {
    pub(in crate::visual) fn register_command_palette_action(
        &mut self,
        action: CommandPaletteStoryAction,
    ) {
        if matches!(
            action,
            CommandPaletteStoryAction::KeyboardExecute | CommandPaletteStoryAction::KeyboardClose
        ) && !self.button_focused
        {
            self.last_action = "command_palette_keyboard_without_focus";
            self.last_event = "command_palette_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.live.command_palette.apply_action(action);
        if action == CommandPaletteStoryAction::Focus {
            self.button_focused = true;
        }
        if action == CommandPaletteStoryAction::Hover {
            self.preview_hovered = true;
        }
        self.apply_command_palette_update(update);
        self.last_setting = "command_palette.interaction";
        self.last_setting_value = self.live.command_palette.callback_action();
    }

    pub(in crate::visual) fn register_color_picker_action(&mut self, action: ColorPickerAction) {
        let update = self.live.color_picker.apply_action(action);
        if update.count_action {
            self.action_count += 1;
        }
        if action == ColorPickerAction::Focus {
            self.button_focused = true;
        }
        if action == ColorPickerAction::Hover {
            self.preview_hovered = true;
        }
        self.apply_color_picker_update(update);
        self.last_setting = update.setting;
        self.last_setting_value = self.live.color_picker.callback_action();
    }

    pub(in crate::visual) fn register_settings_list_action(
        &mut self,
        action: SettingsListStoryAction,
    ) {
        if action == SettingsListStoryAction::KeyboardNext && !self.button_focused {
            self.last_action = "settings_keyboard_without_focus";
            self.last_event = "settings_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.live.settings_list.apply_action(action);
        if action == SettingsListStoryAction::FocusField {
            self.button_focused = true;
        }
        if action == SettingsListStoryAction::HoverField {
            self.preview_hovered = true;
        }
        self.apply_settings_list_update(update);
        self.last_setting = update.setting;
        self.last_setting_value = self.live.settings_list.callback_action();
    }

    pub(in crate::visual) fn register_diagnostics_list_action(
        &mut self,
        action: DiagnosticsListStoryAction,
    ) {
        if action == DiagnosticsListStoryAction::KeyboardNavigate && !self.button_focused {
            self.last_action = "diagnostic_keyboard_without_focus";
            self.last_event = "diagnostic_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let update = self.live.diagnostics_list.apply_action(action);
        if action == DiagnosticsListStoryAction::FocusList {
            self.button_focused = true;
        }
        if action == DiagnosticsListStoryAction::HoverItem {
            self.preview_hovered = true;
        }
        self.apply_diagnostics_list_update(update);
        self.last_setting = update.setting;
        self.last_setting_value = self.live.diagnostics_list.callback_action();
    }

    pub(in crate::visual) fn register_layout_action(&mut self, action: LayoutStoryAction) {
        self.action_count += 1;
        let update = self.live.layout.apply_action(action);
        if matches!(
            action,
            LayoutStoryAction::RowFocus
                | LayoutStoryAction::ColumnFocus
                | LayoutStoryAction::StackFocus
                | LayoutStoryAction::GridFocus
                | LayoutStoryAction::AlignCenterFocus
        ) {
            self.button_focused = true;
        }
        if matches!(
            action,
            LayoutStoryAction::RowHover
                | LayoutStoryAction::ColumnHover
                | LayoutStoryAction::StackHover
                | LayoutStoryAction::GridHover
                | LayoutStoryAction::AlignCenterHover
        ) {
            self.preview_hovered = true;
        }
        self.apply_layout_update(update);
        self.last_setting = "layout.interaction";
        self.last_setting_value = self.live.layout.callback();
    }

    pub(in crate::visual) fn apply_color_picker_update(&mut self, update: ColorPickerUpdate) {
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn apply_command_palette_update(&mut self, update: CommandPaletteUpdate) {
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn apply_settings_list_update(&mut self, update: SettingsListUpdate) {
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn apply_diagnostics_list_update(
        &mut self,
        update: DiagnosticsListUpdate,
    ) {
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn apply_drag_and_drop_update(&mut self, update: DragAndDropUpdate) {
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }

    pub(in crate::visual) fn apply_layout_update(&mut self, update: LayoutStoryUpdate) {
        self.last_action = update.action;
        self.last_event = update.event;
        self.state_label = update.state;
    }
}
