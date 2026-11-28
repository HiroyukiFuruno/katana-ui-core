use super::{StorybookButtonOperation as Operation, StorybookWindowState, menu};
use crate::visual::search_box_screen_state::SearchBoxScreenAction;

pub(super) fn apply(operation: &Operation, state: &mut StorybookWindowState) -> bool {
    match operation {
        Operation::SearchStateRead => apply_search(state, SearchBoxScreenAction::StateRead),
        Operation::SearchTypeQuery => apply_search(state, SearchBoxScreenAction::TypeQuery),
        Operation::SearchSubmit => apply_search(state, SearchBoxScreenAction::Submit),
        Operation::SearchClear => apply_search(state, SearchBoxScreenAction::Clear),
        Operation::SearchCaseToggle => apply_search(state, SearchBoxScreenAction::ToggleCase),
        Operation::SearchRegexToggle => apply_search(state, SearchBoxScreenAction::ToggleRegex),
        Operation::MenuOpen => menu::apply_menu_open(state),
        Operation::MenuClose => menu::apply_menu_close(state),
        Operation::MenuSelect(index) => menu::apply_menu_select(state, *index),
        Operation::MenuDisabledItem => {}
        Operation::MenuShortcutActivation => menu::apply_menu_shortcut(state),
        _ => return false,
    }
    true
}

fn apply_search(state: &mut StorybookWindowState, action: SearchBoxScreenAction) {
    state.screen_state.register_search_box_action(action);
}
