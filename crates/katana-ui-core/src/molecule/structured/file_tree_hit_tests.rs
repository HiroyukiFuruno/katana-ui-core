use super::{
    FileTree, FileTreeAction, FileTreeHitRect, FileTreeHitTestInput, FileTreeItem, FileTreeState,
};

use crate::render_model::UiCursor;

#[test]
fn hit_target_accounts_for_scroll_offset() -> Result<(), String> {
    let items = sample_items();
    let target = FileTree::hit_target_with_state(
        &items,
        &FileTreeState::default(),
        FileTreeHitTestInput {
            pointer_x: 24,
            pointer_y: 1,
            scroll_offset_y: 96,
        },
        240,
    )
    .ok_or_else(|| "scrolled file row should expose a KUC hit target".to_string())?;

    assert_eq!("katana/nested/b.md", target.item_id);
    assert_eq!(
        FileTreeHitRect {
            x: 0,
            y: 0,
            width: 240,
            height: 22,
        },
        target.rect
    );
    Ok(())
}

#[test]
fn hit_target_ignores_file_tree_label_row() {
    let items = sample_items();
    let target = FileTree::hit_target_with_state(
        &items,
        &FileTreeState::default(),
        FileTreeHitTestInput {
            pointer_x: 24,
            pointer_y: 1,
            scroll_offset_y: 0,
        },
        240,
    );

    assert_eq!(None, target);
}

#[test]
fn hit_test_with_state_skips_files_inside_collapsed_directory() {
    let items = sample_items();
    let state = FileTreeState::default().collapsed("katana/nested");
    let action = FileTree::hit_test_with_state(
        &items,
        &state,
        FileTreeHitTestInput {
            pointer_x: 24,
            pointer_y: 97,
            scroll_offset_y: 0,
        },
    );

    assert_eq!(FileTreeAction::None, action);
}

#[test]
fn cursor_for_hit_uses_tree_view_row_cursor_contract() {
    let items = sample_items();
    let cursor = FileTree::cursor_for_hit_with_state(
        &items,
        &FileTreeState::default(),
        FileTreeHitTestInput {
            pointer_x: 24,
            pointer_y: 25,
            scroll_offset_y: 0,
        },
    );

    assert_eq!(UiCursor::Pointer, cursor);
}

#[path = "file_tree_hit_tests/hit_row_returns.rs"]
mod hit_row_returns;
use hit_row_returns::sample_items;
