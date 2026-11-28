use super::{
    StorybookButtonOperation as Operation, StorybookWindowState, disabled_preview_action_is_blocked,
};

pub(super) fn apply(operation: &Operation, state: &mut StorybookWindowState) -> bool {
    match operation {
        Operation::CheckboxStateRead => {
            if !disabled_preview_action_is_blocked(state) {
                state.screen_state.register_checkbox_state_read();
            }
        }
        Operation::CheckboxToggle(index) => apply_checkbox_toggle(state, *index),
        Operation::CheckboxToggleFocused => apply_checkbox_focused(state),
        Operation::CheckboxReset => apply_checkbox_reset(state),
        Operation::RadioStateRead => state.screen_state.register_radio_state_read(),
        Operation::RadioSelect => apply_radio_select(state),
        Operation::RadioSelectIndex(index) => apply_radio_select_index(state, *index),
        Operation::RadioReset => apply_radio_reset(state),
        Operation::ComboStateRead => state.screen_state.register_selection_action(
            crate::visual::selection_screen_state::SelectionScreenAction::ComboStateRead,
        ),
        Operation::ComboFilter => state.screen_state.register_selection_action(
            crate::visual::selection_screen_state::SelectionScreenAction::ComboFilter,
        ),
        Operation::ComboSelect => state.screen_state.register_selection_action(
            crate::visual::selection_screen_state::SelectionScreenAction::ComboOption(1),
        ),
        Operation::ComboReset => state.screen_state.register_selection_action(
            crate::visual::selection_screen_state::SelectionScreenAction::ComboReset,
        ),
        _ => return false,
    }
    true
}

fn apply_checkbox_toggle(state: &mut StorybookWindowState, index: usize) {
    if !disabled_preview_action_is_blocked(state) {
        state.screen_state.register_checkbox_toggle_at(index);
    }
}
fn apply_checkbox_focused(state: &mut StorybookWindowState) {
    if !disabled_preview_action_is_blocked(state) {
        state.screen_state.register_checkbox_toggle();
    }
}
fn apply_checkbox_reset(state: &mut StorybookWindowState) {
    if !disabled_preview_action_is_blocked(state) {
        state.screen_state.register_checkbox_reset();
    }
}
fn apply_radio_select(state: &mut StorybookWindowState) {
    if !disabled_preview_action_is_blocked(state) {
        state.screen_state.register_radio_select();
    }
}
fn apply_radio_select_index(state: &mut StorybookWindowState, index: usize) {
    if !disabled_preview_action_is_blocked(state) {
        state.screen_state.register_radio_select_index(index);
    }
}
fn apply_radio_reset(state: &mut StorybookWindowState) {
    if !disabled_preview_action_is_blocked(state) {
        state.screen_state.register_radio_reset();
    }
}
