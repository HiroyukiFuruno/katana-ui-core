use super::shortcut_cheatsheet_fixture::{
    DEFAULT_GROUP_COUNT, DEFAULT_ITEM_COUNT, EXPANDED_GROUP_COUNT, EXPANDED_ITEM_COUNT,
    FILTERED_RESULT_COUNT, FORMAT_ID, QUERY_CATEGORY, assert_query_event, assert_selected_event,
    cheatsheet_with_group_count, cheatsheet_with_item_count, default_cheatsheet,
};

use katana_ui_core::molecule::{
    ShortcutCheatsheet, ShortcutCheatsheetAction, ShortcutCheatsheetLayout,
};

const MAX_SCROLL_OFFSET: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::visual) struct ShortcutCheatsheetScreenState {
    cheatsheet: ShortcutCheatsheet,
    option_state: ShortcutCheatsheetOptionState,
    callback_action: &'static str,
    pub(in crate::visual) focused: bool,
    pub(in crate::visual) hovered: bool,
    pub(in crate::visual) scroll_offset: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) struct ShortcutCheatsheetOptionState {
    pub(in crate::visual) label_editor_keys: bool,
    pub(in crate::visual) group_count: usize,
    pub(in crate::visual) group_title_navigation: bool,
    pub(in crate::visual) item_count: usize,
    pub(in crate::visual) item_combo_command_shift_p: bool,
    pub(in crate::visual) group_layout_one_column: bool,
    pub(in crate::visual) query_category: bool,
    pub(in crate::visual) selected_format: bool,
    pub(in crate::visual) result_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) struct ShortcutCheatsheetUpdate {
    pub(in crate::visual) action: &'static str,
    pub(in crate::visual) event: &'static str,
    pub(in crate::visual) state: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_options_ignore_unknown_settings_and_scroll_labels_cover_each_offset() {
        let mut state = ShortcutCheatsheetScreenState::default();
        state.apply_option("unknown");
        assert_eq!("none", state.callback_action());
        assert_eq!("scroll=0", state.scroll_label());

        assert_eq!("scroll=1", state.scroll_results().state);
        assert_eq!("scroll=2", state.scroll_results().state);
        assert_eq!("scroll=3", state.scroll_results().state);
    }
}

#[path = "shortcut_cheatsheet_state/scroll.rs"]
mod scroll;

#[path = "shortcut_cheatsheet_state/apply_option_state.rs"]
mod apply_option_state;
