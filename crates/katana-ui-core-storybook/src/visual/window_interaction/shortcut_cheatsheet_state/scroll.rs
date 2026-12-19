use super::{MAX_SCROLL_OFFSET, ShortcutCheatsheetScreenState, ShortcutCheatsheetUpdate};

impl ShortcutCheatsheetScreenState {
    pub(in crate::visual) fn scroll_results(&mut self) -> ShortcutCheatsheetUpdate {
        self.scroll_offset = (self.scroll_offset + 1).min(MAX_SCROLL_OFFSET);
        ShortcutCheatsheetUpdate::new(
            "shortcut_cheatsheet_scroll",
            "scroll_by",
            self.scroll_label(),
        )
    }

    pub(super) fn scroll_label(&self) -> &'static str {
        match self.scroll_offset {
            0 => "scroll=0",
            1 => "scroll=1",
            2 => "scroll=2",
            _ => "scroll=3",
        }
    }
}

impl ShortcutCheatsheetUpdate {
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
