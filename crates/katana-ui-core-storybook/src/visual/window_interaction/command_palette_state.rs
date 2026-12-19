use katana_ui_core::molecule::{
    CommandKeyboardInput, CommandLauncherAction, CommandLauncherEvent, CommandPalette,
    CommandResultRow, HighlightMove,
};

use katana_ui_core::{
    component::ComponentAction,
    interaction::{UiAction, UiActionResult},
};

const DEFAULT_ROW_COUNT: usize = 5;

const EXPANDED_ROW_COUNT: usize = 50;

const THEME_QUERY: &str = "theme";

const THEME_ROW_INDEX: usize = 2;

const HIGHLIGHT_MOVE_COUNT: usize = THEME_ROW_INDEX;

#[derive(Debug, Clone, PartialEq)]
pub(in crate::visual) struct CommandPaletteScreenState {
    palette: CommandPalette,
    option_state: CommandPaletteOptionState,
    callback_action: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) struct CommandPaletteOptionState {
    pub(in crate::visual) row_count: usize,
    pub(in crate::visual) provider_group_workspace_editor_app: bool,
    pub(in crate::visual) shortcut_display_visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) enum CommandPaletteStoryAction {
    Hover,
    Focus,
    KeyboardExecute,
    KeyboardClose,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) struct CommandPaletteUpdate {
    pub(in crate::visual) action: &'static str,
    pub(in crate::visual) event: &'static str,
    pub(in crate::visual) state: &'static str,
}

#[path = "command_palette_state/assert_command_row.rs"]
mod assert_command_row;
use assert_command_row::{
    assert_executed_row, assert_highlight_event, assert_highlighted_row,
    command_palette_with_provider_groups, command_palette_with_rows,
};

#[path = "command_palette_state/apply_option_state.rs"]
mod apply_option_state;
