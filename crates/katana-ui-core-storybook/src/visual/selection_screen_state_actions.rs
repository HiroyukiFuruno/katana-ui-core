use super::selection_screen_state::{
    SelectionScreenAction, SelectionScreenState, SelectionScreenUpdate,
};

use super::selection_screen_state_labels::{
    select_read_state, select_scroll_state, select_state, selection_list_state,
};

#[path = "selection_screen_state_combo_actions.rs"]
mod combo_actions;

const FOURTH_LIST_INDEX: usize = 3;

const MAX_SELECTION_SCROLL_OFFSET: usize = 3;

#[cfg(test)]
#[path = "selection_screen_state_actions/tests.rs"]
mod tests;

#[path = "selection_screen_state_actions/select_list_selection.rs"]
mod select_list_selection;

#[path = "selection_screen_state_actions/apply.rs"]
mod apply;
