use super::{
    SplitPaneStoryAction, StorybookWindowState, dedicated_dod_molecule_split_pane, preview_detail,
};
#[cfg(test)]
use crate::visual::window_interaction::split_pane_operation::SplitPaneStoryState;

pub(in crate::visual::window_interaction) struct SplitPaneHit;

impl SplitPaneHit {
    pub(in crate::visual::window_interaction) fn operation_at(
        state: &StorybookWindowState,
        x: usize,
        y: usize,
    ) -> Option<SplitPaneStoryAction> {
        if state.selected_page != "split-pane" {
            return None;
        }
        let origin = preview_detail::component_action_hit_rect(state.selected_page);
        if dedicated_dod_molecule_split_pane::resize_handle_rect(origin.x, origin.y).contains(x, y)
        {
            return Some(SplitPaneStoryAction::Resize);
        }
        if dedicated_dod_molecule_split_pane::handle_drag_rect(origin.x, origin.y).contains(x, y) {
            return Some(SplitPaneStoryAction::Drag);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_resize_requires_focus() {
        let mut state = SplitPaneStoryState::default();
        let update = state.apply_action(SplitPaneStoryAction::Keyboard);
        assert_eq!("split_pane_keyboard_without_focus", update.action);
        assert_eq!("focused=false", update.state);
    }
}
