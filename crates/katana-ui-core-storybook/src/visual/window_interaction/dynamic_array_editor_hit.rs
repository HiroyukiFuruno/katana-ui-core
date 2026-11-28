use super::super::StorybookWindowState;
use crate::visual::dedicated_dynamic_array_editor;
use crate::visual::preview_detail;

pub(in crate::visual::window_interaction) fn operation_at(
    state: &StorybookWindowState,
    x: usize,
    y: usize,
) -> Option<super::DynamicArrayEditorAction> {
    if state.selected_page != "dynamic-array-editor" {
        return None;
    }
    let base = preview_detail::component_action_hit_rect(state.selected_page);
    dedicated_dynamic_array_editor::action_at(base.x, base.y, x, y)
}
