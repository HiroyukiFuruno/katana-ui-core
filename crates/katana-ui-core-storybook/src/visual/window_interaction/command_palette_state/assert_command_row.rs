use super::{
    CommandKeyboardInput, CommandLauncherAction, CommandLauncherEvent, CommandPalette,
    CommandPaletteScreenState, CommandPaletteUpdate, CommandResultRow, THEME_ROW_INDEX,
};

impl CommandPaletteScreenState {
    #[cfg(test)]
    pub(in crate::visual) fn highlighted_index(&self) -> Option<usize> {
        self.palette.command_highlighted_index_model()
    }

    pub(super) fn apply_keyboard_close(&mut self) -> CommandPaletteUpdate {
        let events = self
            .palette
            .apply_launcher_action(CommandLauncherAction::Keyboard(
                CommandKeyboardInput::Escape,
            ));
        assert_closed(&events);
        self.callback_action = "command_palette_keyboard_close";
        CommandPaletteUpdate::new(
            "command_palette_keyboard_close",
            "command_palette_closed",
            "closed=true",
        )
    }
}

pub(super) fn assert_highlight_event(events: &[CommandLauncherEvent]) {
    assert!(
        matches!(
            events,
            [CommandLauncherEvent::ResultHighlighted {
                index: Some(THEME_ROW_INDEX),
                ..
            }]
        ),
        "core command palette must move highlight to the requested row"
    );
}

pub(super) fn assert_highlighted_row(events: &[CommandLauncherEvent], index: usize, id: &str) {
    assert!(
        matches!(
            events,
            [CommandLauncherEvent::ResultHighlighted {
                index: Some(actual_index),
                id: Some(actual_id),
            }] if *actual_index == index && actual_id == id
        ),
        "core command palette must move highlight through keyboard"
    );
}

pub(super) fn assert_executed_row(events: &[CommandLauncherEvent], id: &str) {
    assert!(
        matches!(
            events,
            [CommandLauncherEvent::ResultExecuted { id: actual_id }] if actual_id == id
        ),
        "core command palette must execute the highlighted result"
    );
}

pub(super) fn assert_closed(events: &[CommandLauncherEvent]) {
    assert!(
        matches!(events, [CommandLauncherEvent::Closed]),
        "core command palette must close through keyboard escape"
    );
}

impl CommandPaletteUpdate {
    pub(super) const fn new(
        action: &'static str,
        event: &'static str,
        state: &'static str,
    ) -> Self {
        Self {
            action,
            event,
            state,
        }
    }
}

pub(super) fn command_palette_with_rows(count: usize) -> CommandPalette {
    let mut palette = CommandPalette::new("Command palette");
    for index in 0..count {
        palette = palette.result_row(command_row(index));
    }
    palette
}

pub(super) fn command_palette_with_provider_groups() -> CommandPalette {
    CommandPalette::new("Command palette")
        .result_row(CommandResultRow::new("workspace", "Workspace").provider_id("workspace"))
        .result_row(CommandResultRow::new("editor", "Editor").provider_id("editor"))
        .result_row(CommandResultRow::new("app", "App").provider_id("app"))
}

pub(super) fn command_row(index: usize) -> CommandResultRow {
    match index {
        0 => CommandResultRow::new("open", "Open File"),
        1 => CommandResultRow::new("format", "Format Document"),
        THEME_ROW_INDEX => CommandResultRow::new("theme", "Theme Preferences"),
        _ => CommandResultRow::new(format!("row-{index}"), format!("Command {index}")),
    }
}
