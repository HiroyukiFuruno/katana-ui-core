use super::{
    FileTree, FileTreeAction, FileTreeHitRect, FileTreeHitTarget, FileTreeHitTestInput,
    FileTreeItem, FileTreeState, MIN_VIEWPORT_EXTENT, TreeViewAction, TreeViewHitRect,
    TreeViewHitTestInput, UiAction, UiCursor, UiHostActionPlan, UiTreeRowActionKind,
    file_tree_model, tree_row_cursor,
};

impl FileTree {
    #[must_use]
    pub fn selected_item_id(actions: &[UiAction]) -> Option<&str> {
        actions.iter().find_map(selected_value)
    }

    #[must_use]
    pub fn action_from_host_plan(plan: &UiHostActionPlan) -> Option<FileTreeAction> {
        let target = plan.tree_row_action_target()?;
        Some(match target.action_kind {
            UiTreeRowActionKind::Select => FileTreeAction::SelectFile {
                file_id: target.node_id,
            },
            UiTreeRowActionKind::Toggle => FileTreeAction::ToggleDirectory {
                directory_id: target.node_id,
            },
            UiTreeRowActionKind::Focus => FileTreeAction::FocusItem {
                item_id: target.node_id,
            },
        })
    }

    #[must_use]
    pub fn hit_test(items: &[FileTreeItem], input: FileTreeHitTestInput) -> FileTreeAction {
        Self::hit_test_with_state(items, &FileTreeState::default(), input)
    }

    #[must_use]
    pub fn hit_test_with_state(
        items: &[FileTreeItem],
        state: &FileTreeState,
        input: FileTreeHitTestInput,
    ) -> FileTreeAction {
        let tree = file_tree_model::tree_view(items, "", state);
        file_tree_action_from_tree_action(tree.hit_test(TreeViewHitTestInput {
            pointer_x: input.pointer_x,
            pointer_y: input.pointer_y,
            scroll_offset_y: input.scroll_offset_y,
        }))
    }

    #[must_use]
    pub fn hit_target_with_state(
        items: &[FileTreeItem],
        state: &FileTreeState,
        input: FileTreeHitTestInput,
        viewport_width: u32,
    ) -> Option<FileTreeHitTarget> {
        let tree = file_tree_model::tree_view(items, "", state);
        let target = tree.hit_target(
            TreeViewHitTestInput {
                pointer_x: input.pointer_x,
                pointer_y: input.pointer_y,
                scroll_offset_y: input.scroll_offset_y,
            },
            viewport_width,
        )?;
        let action = file_tree_action_from_tree_action(target.action);
        let item_id = item_id_for_action(&action)?.to_string();
        Some(FileTreeHitTarget {
            item_id,
            rect: file_tree_rect_from_tree_rect(target.rect),
            cursor: tree_row_cursor(items, state),
            action,
        })
    }

    #[must_use]
    pub fn cursor_for_hit_with_state(
        items: &[FileTreeItem],
        state: &FileTreeState,
        input: FileTreeHitTestInput,
    ) -> UiCursor {
        Self::hit_target_with_state(items, state, input, MIN_VIEWPORT_EXTENT)
            .map(|target| target.cursor)
            .unwrap_or(UiCursor::Default)
    }
}

pub(super) fn file_tree_action_from_tree_action(action: TreeViewAction) -> FileTreeAction {
    match action {
        TreeViewAction::SelectNode { node_id } => FileTreeAction::SelectFile { file_id: node_id },
        TreeViewAction::ToggleNode { node_id } => FileTreeAction::ToggleDirectory {
            directory_id: node_id,
        },
        TreeViewAction::FocusNode { node_id } => FileTreeAction::FocusItem { item_id: node_id },
        TreeViewAction::HoverNode { .. } => FileTreeAction::None,
        TreeViewAction::None => FileTreeAction::None,
    }
}

pub(super) fn file_tree_rect_from_tree_rect(rect: TreeViewHitRect) -> FileTreeHitRect {
    FileTreeHitRect {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
    }
}

pub(super) fn selected_value(action: &UiAction) -> Option<&str> {
    let UiAction::SetValue { value, .. } = action else {
        return None;
    };
    Some(value.as_str())
}

pub(super) fn item_id_for_action(action: &FileTreeAction) -> Option<&str> {
    match action {
        FileTreeAction::SelectFile { file_id } => Some(file_id),
        FileTreeAction::ToggleDirectory { directory_id } => Some(directory_id),
        FileTreeAction::FocusItem { item_id } => Some(item_id),
        FileTreeAction::None => None,
    }
}
