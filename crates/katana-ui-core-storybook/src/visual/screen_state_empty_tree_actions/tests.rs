use super::*;
#[cfg(test)]
use crate::visual::screen_state::screen_state_empty_tree_actions::tree_view_register::tree_core_pointer_y;

#[test]
fn empty_state_actions_cover_pointer_hover_focus_and_keyboard_contracts() {
    let mut state = StorybookScreenState::default();
    state.register_empty_state_keyboard_action();
    assert_eq!(state.last_event, "empty_state_keyboard_ignored");
    state.register_empty_state_primary_action();
    state.register_empty_state_hover();
    state.register_empty_state_focus();
    state.register_empty_state_keyboard_action();

    assert!(state.preview_hovered);
    assert!(state.button_focused);
    assert_eq!(state.last_setting_value, "reload");
}

#[test]
fn tree_actions_cover_hit_testing_typed_results_and_scroll_retention() {
    let mut state = StorybookScreenState::default();
    state.register_tree_view_keyboard_select();
    assert_eq!(state.last_event, "tree_keyboard_ignored");
    state.register_tree_view_hover();
    state.register_tree_view_focus();
    state.register_tree_view_keyboard_select();
    state.register_tree_view_pointer_click(24, 6);
    state.register_tree_view_pointer_click(usize::MAX, usize::MAX);
    state.register_tree_view_scroll_retention();
    assert!(state.scroll_tree_view(1.0));
    assert!(state.scroll_tree_view(-1.0));
    while state.scroll_tree_view(-1.0) {}
    assert!(!state.scroll_tree_view(-1.0));

    state.apply_tree_view_action(FileTreeAction::SelectFile {
        file_id: TREE_FILE_ID.to_string(),
    });
    state.apply_tree_view_action(FileTreeAction::ToggleDirectory {
        directory_id: "katana".to_string(),
    });
    state.apply_tree_view_action(FileTreeAction::FocusItem {
        item_id: TREE_FILE_ID.to_string(),
    });
    state.apply_tree_view_action(FileTreeAction::None);

    assert_eq!(state.last_event, "tree_click_ignored");
    let second_row_hit_y = katana_ui_core::molecule::TreeView::row_height() + 1;
    assert_eq!(tree_core_pointer_y(6, 0), second_row_hit_y);
    assert_eq!(
        tree_core_pointer_y(30, TREE_SCROLL_OFFSET),
        second_row_hit_y
    );
}
