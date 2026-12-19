use super::{
    TreeNode, TreeNodeKind, TreeView, TreeViewAction, TreeViewHitRect, TreeViewHitTestInput,
};

use crate::interaction::UiAction;

use crate::layout::{ScrollArea, ScrollAxis};

use crate::render_model::{UiCursor, UiHostActionPlan, UiTree, UiTreeRowActionKind};

#[path = "file_tree_model.rs"]
mod file_tree_model;

#[path = "file_tree_types.rs"]
mod file_tree_types;

#[cfg(feature = "egui")]
pub(crate) use file_tree_types::FileTreeReadOnlyRow;

pub use file_tree_types::{
    FileTree, FileTreeAction, FileTreeHitRect, FileTreeHitTarget, FileTreeHitTestInput,
    FileTreeItem, FileTreeState,
};

const MIN_VIEWPORT_EXTENT: u32 = 1;

#[cfg(test)]
#[path = "file_tree/tests.rs"]
mod tests;

#[path = "file_tree/hit_action_state.rs"]
mod hit_action_state;
#[cfg(test)]
use hit_action_state::{file_tree_action_from_tree_action, item_id_for_action};

#[path = "file_tree/state_hit_render.rs"]
mod state_hit_render;
use state_hit_render::tree_row_cursor;
