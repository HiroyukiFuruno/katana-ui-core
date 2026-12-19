use super::screen_state_tree_ids::tree_static_id;

use super::{
    EmptyState, EmptyStateAction, EmptyStateActionId, EmptyStateEvent, FileTree, FileTreeAction,
    FileTreeHitTestInput, FileTreeItem, FileTreeState, StorybookScreenState, UiAction,
};

const TREE_FILE_ID: &str = "katana/a.md";

const TREE_NESTED_FILE_ID: &str = "katana/nested/b.md";

const TREE_ROW_TEXT_HIT_X: u32 = 24;

const TREE_VIEWPORT_WIDTH: u32 = 240;

const TREE_VIEWPORT_HEIGHT: u32 = 120;

const TREE_SCROLL_OFFSET: u32 = 96;

#[cfg(test)]
#[path = "screen_state_empty_tree_actions/tests.rs"]
mod tests;

#[path = "screen_state_empty_tree_actions/tree_view_register.rs"]
mod tree_view_register;

#[path = "screen_state_empty_tree_actions/register_empty_state.rs"]
mod register_empty_state;
use register_empty_state::tree_items;
