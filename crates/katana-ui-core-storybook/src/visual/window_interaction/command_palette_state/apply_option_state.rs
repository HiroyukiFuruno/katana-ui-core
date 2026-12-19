use super::{
    CommandKeyboardInput, CommandLauncherAction, CommandLauncherEvent, CommandPaletteOptionState,
    CommandPaletteScreenState, CommandPaletteStoryAction, CommandPaletteUpdate, ComponentAction,
    DEFAULT_ROW_COUNT, EXPANDED_ROW_COUNT, HIGHLIGHT_MOVE_COUNT, HighlightMove, THEME_QUERY,
    THEME_ROW_INDEX, UiAction, UiActionResult, assert_executed_row, assert_highlight_event,
    assert_highlighted_row, command_palette_with_provider_groups, command_palette_with_rows,
};

impl Default for CommandPaletteOptionState {
    fn default() -> Self {
        Self {
            row_count: DEFAULT_ROW_COUNT,
            provider_group_workspace_editor_app: false,
            shortcut_display_visible: true,
        }
    }
}

impl Default for CommandPaletteScreenState {
    fn default() -> Self {
        Self {
            palette: command_palette_with_rows(DEFAULT_ROW_COUNT),
            option_state: CommandPaletteOptionState::default(),
            callback_action: "none",
        }
    }
}

impl CommandPaletteScreenState {
    pub(in crate::visual) fn apply_action(
        &mut self,
        action: CommandPaletteStoryAction,
    ) -> CommandPaletteUpdate {
        match action {
            CommandPaletteStoryAction::Hover => self.apply_hover(),
            CommandPaletteStoryAction::Focus => self.apply_focus(),
            CommandPaletteStoryAction::KeyboardExecute => self.apply_keyboard_execute(),
            CommandPaletteStoryAction::KeyboardClose => self.apply_keyboard_close(),
        }
    }

    pub(in crate::visual) fn apply_option(&mut self, setting: &str) {
        match setting {
            "command_palette.query" => self.apply_query(),
            "command_palette.highlight" => self.apply_highlight(),
            "command_palette.row_count" => self.apply_row_count(),
            "command_palette.provider_group" => self.apply_provider_group(),
            "command_palette.shortcut_display" => self.apply_shortcut_display(),
            _ => {}
        }
    }

    #[cfg(test)]
    pub(in crate::visual) fn query(&self) -> &str {
        self.palette.query_model()
    }

    #[cfg(test)]
    pub(in crate::visual) fn row_count(&self) -> usize {
        self.palette.result_rows_model().len()
    }

    #[cfg(test)]
    pub(in crate::visual) const fn option_state(&self) -> CommandPaletteOptionState {
        self.option_state
    }

    pub(in crate::visual) const fn callback_action(&self) -> &'static str {
        self.callback_action
    }

    pub(super) fn apply_query(&mut self) {
        let events = self
            .palette
            .apply_launcher_action(CommandLauncherAction::SetQuery(THEME_QUERY.to_string()));
        assert_query_events(&events);
        self.callback_action = "command_palette_query";
    }

    pub(super) fn apply_highlight(&mut self) {
        let mut events = Vec::new();
        for _ in 0..HIGHLIGHT_MOVE_COUNT {
            events = self
                .palette
                .apply_launcher_action(CommandLauncherAction::MoveHighlight(HighlightMove::Next));
        }
        assert_highlight_event(&events);
        self.callback_action = "command_palette_highlight";
    }

    pub(super) fn apply_row_count(&mut self) {
        self.palette = command_palette_with_rows(EXPANDED_ROW_COUNT);
        self.option_state.row_count = EXPANDED_ROW_COUNT;
        self.callback_action = "command_palette_row_count";
    }

    pub(super) fn apply_provider_group(&mut self) {
        self.palette = command_palette_with_provider_groups();
        self.option_state.provider_group_workspace_editor_app = true;
        self.callback_action = "command_palette_provider_group";
    }

    pub(super) fn apply_shortcut_display(&mut self) {
        self.option_state.shortcut_display_visible = false;
        self.callback_action = "command_palette_shortcut_display";
    }

    pub(super) fn apply_hover(&mut self) -> CommandPaletteUpdate {
        let result = self.apply_core_action(UiAction::hover(self.palette.state_id().clone(), true));
        assert!(result.handled, "core command palette must handle hover");
        self.callback_action = "command_palette_hover";
        CommandPaletteUpdate::new(
            "command_palette_hover",
            "command_palette_hovered",
            "hover=true",
        )
    }

    pub(super) fn apply_focus(&mut self) -> CommandPaletteUpdate {
        let result = self.apply_core_action(UiAction::focus(self.palette.state_id().clone()));
        assert!(result.handled, "core command palette must handle focus");
        self.callback_action = "command_palette_focus";
        CommandPaletteUpdate::new(
            "command_palette_focus",
            "command_palette_focused",
            "focus=true",
        )
    }

    pub(super) fn apply_keyboard_execute(&mut self) -> CommandPaletteUpdate {
        let highlight = self
            .palette
            .apply_launcher_action(CommandLauncherAction::Keyboard(
                CommandKeyboardInput::ArrowDown,
            ));
        assert_highlighted_row(&highlight, 1, "format");
        let events = self
            .palette
            .apply_launcher_action(CommandLauncherAction::Keyboard(CommandKeyboardInput::Enter));
        assert_executed_row(&events, "format");
        self.callback_action = "command_palette_keyboard_execute";
        CommandPaletteUpdate::new(
            "command_palette_keyboard_execute",
            "command_palette_result_executed",
            "executed=format",
        )
    }

    pub(super) fn apply_core_action(&mut self, action: UiAction) -> UiActionResult {
        self.palette.apply_action(&action)
    }
}

pub(super) fn assert_query_events(events: &[CommandLauncherEvent]) {
    assert!(
        matches!(
            events,
            [
                CommandLauncherEvent::QueryChanged(value),
                CommandLauncherEvent::ResultHighlighted { index: Some(THEME_ROW_INDEX), .. }
            ] if value == THEME_QUERY
        ),
        "core command palette must update query and highlight matching result"
    );
}
