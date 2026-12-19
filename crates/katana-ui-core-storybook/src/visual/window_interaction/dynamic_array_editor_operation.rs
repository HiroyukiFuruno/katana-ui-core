use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::molecule::{
    ArrayEditorItem, DynamicArrayEditor, DynamicArrayEditorAction as CoreDynamicArrayEditorAction,
    DynamicArrayEditorEvent,
};

#[path = "dynamic_array_editor_hit.rs"]
mod hit;

pub(super) use hit::operation_at;

const DEFAULT_ITEM_COUNT: usize = 3;

const FIRST_ROW_INDEX: usize = 0;

const SECOND_ROW_INDEX: usize = 1;

#[cfg(test)]
const VISIBLE_ROW_COUNT: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) enum DynamicArrayEditorAction {
    Add,
    Remove,
    Reorder,
    Hover,
    Focus,
    KeyboardEdit,
}

#[derive(Debug, Clone, PartialEq)]
pub(in crate::visual) struct DynamicArrayEditorScreenState {
    editor: DynamicArrayEditor,
    callback_event: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) struct DynamicArrayUpdate {
    pub(in crate::visual) action: &'static str,
    pub(in crate::visual) event: &'static str,
    pub(in crate::visual) state: &'static str,
}

impl DynamicArrayUpdate {
    const fn new(action: &'static str, event: &'static str, state: &'static str) -> Self {
        Self {
            action,
            event,
            state,
        }
    }
}

#[cfg(test)]
#[path = "dynamic_array_editor_operation/tests.rs"]
mod tests;

#[path = "dynamic_array_editor_operation/assert_label_row.rs"]
mod assert_label_row;
use assert_label_row::{
    assert_added, assert_edited, assert_removed, assert_reordered, assert_valid, row,
};

#[path = "dynamic_array_editor_operation/editor_item_apply.rs"]
mod editor_item_apply;
