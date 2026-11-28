use super::{StorybookButtonOperation as Operation, StorybookWindowState};

pub(super) fn apply(operation: &Operation, state: &mut StorybookWindowState) -> bool {
    match operation {
        Operation::MenuButtonOpen => state.screen_state.register_menu_button_open(),
        Operation::MenuButtonClose => state.screen_state.register_menu_button_close(),
        Operation::MenuButtonSelect(index) => {
            state.screen_state.register_menu_button_select(*index)
        }
        Operation::MenuButtonDisabledTrigger => {
            state.screen_state.register_menu_button_disabled_trigger()
        }
        Operation::StatusBarSegment(index) => {
            state.screen_state.register_status_bar_segment_click(*index)
        }
        Operation::ToolbarActionButton(index) => apply_toolbar_action(state, *index),
        Operation::TabsControl(action) => state.screen_state.register_tabs_action(*action),
        Operation::TabsPinIcon { tab_id } => {
            state.screen_state.register_tabs_pin_icon_unpin(tab_id)
        }
        Operation::CloseableTabStripSelect { tab_id } => state
            .screen_state
            .register_closeable_tab_strip_select(tab_id),
        Operation::TreeViewPointer {
            pointer_x,
            pointer_y,
        } => state
            .screen_state
            .register_tree_view_pointer_click(*pointer_x, *pointer_y),
        Operation::BreadcrumbSelection(index) => {
            state.screen_state.register_breadcrumb_click(*index)
        }
        _ => return false,
    }
    true
}

fn apply_toolbar_action(state: &mut StorybookWindowState, index: usize) {
    if super::super::toolbar_operation::is_action_disabled(state.preset_index, index) {
        return;
    }
    state.screen_state.register_toolbar_action_button(index);
}
