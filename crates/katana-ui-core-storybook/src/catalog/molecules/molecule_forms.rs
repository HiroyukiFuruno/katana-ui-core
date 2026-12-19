use super::super::{StoryCatalog, StoryExample};

use super::molecule_virtualization;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::{UiAction, UiCallbackLog};

use katana_ui_core::render_model::UiStateId;

use katana_ui_core::{atom, molecule};

const SELECTION_LIST_FOCUSED_INDEX: usize = 12;

fn selection_list_logs(harness_root: &molecule::SelectionList) -> Vec<UiCallbackLog> {
    let target = harness_root.state_id().clone();
    selection_list_apply_actions(harness_root, &target);
    let callback_logs = vec![
        UiCallbackLog::new(
            target.clone(),
            "selection_list_state_read",
            "single=none multi=none focus=none",
            "single=none multi=none focus=none",
        ),
        UiCallbackLog::new(
            target.clone(),
            "selection_list_select_row",
            "single=none multi=none focus=none",
            "single=1 multi=none focus=1",
        ),
        UiCallbackLog::new(
            target.clone(),
            "selection_list_multi_toggle",
            "single=1 multi=none focus=1",
            "single=1 multi=1 focus=1",
        ),
        UiCallbackLog::new(
            target.clone(),
            "selection_list_keyboard_next",
            "single=1 multi=1 focus=1",
            "single=2 multi=1 focus=2",
        ),
        UiCallbackLog::new(
            target.clone(),
            "selection_list_reset",
            "single=2 multi=1 focus=2",
            "single=none multi=none focus=none",
        ),
        UiCallbackLog::new(
            target.clone(),
            "select_box_selected",
            "selected=none",
            "selected=second",
        ),
        UiCallbackLog::new(
            target,
            "set_selected_index",
            "selected=second",
            "selected=third",
        ),
    ];
    callback_logs
}

#[path = "molecule_forms/list_selection_box.rs"]
mod list_selection_box;
pub(super) use list_selection_box::examples;
use list_selection_box::selection_list_apply_actions;
