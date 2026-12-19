#[cfg(feature = "egui")]
use super::FileTreeReadOnlyRow;
use super::{
    FileTree, FileTreeAction, FileTreeHitRect, FileTreeHitTarget, FileTreeItem, FileTreeState,
    MIN_VIEWPORT_EXTENT, ScrollArea, ScrollAxis, TreeNode, TreeNodeKind, TreeView, UiCursor,
    UiTree, file_tree_model,
};

impl FileTree {
    #[cfg(feature = "egui")]
    pub(crate) fn read_only_rows_with_state(
        items: &[FileTreeItem],
        selected_id: &str,
        state: &FileTreeState,
    ) -> Vec<FileTreeReadOnlyRow> {
        file_tree_model::tree_view(items, selected_id, state)
            .items
            .into_iter()
            .map(|node| FileTreeReadOnlyRow {
                id: node.id,
                label: node.label,
                icon: node.icon,
                depth: node.depth,
            })
            .collect()
    }

    #[must_use]
    pub fn render(items: &[FileTreeItem], selected_id: &str, width: u32, height: u32) -> UiTree {
        Self::render_with_offset(items, selected_id, width, height, 0)
    }

    #[must_use]
    pub fn render_with_offset(
        items: &[FileTreeItem],
        selected_id: &str,
        width: u32,
        height: u32,
        offset_y: u32,
    ) -> UiTree {
        Self::render_with_state_and_offset(
            items,
            selected_id,
            width,
            height,
            offset_y,
            &FileTreeState::default(),
        )
    }

    #[must_use]
    pub fn render_with_state_and_offset(
        items: &[FileTreeItem],
        selected_id: &str,
        width: u32,
        height: u32,
        offset_y: u32,
        state: &FileTreeState,
    ) -> UiTree {
        UiTree::new(
            ScrollArea::new()
                .axis(ScrollAxis::Vertical)
                .viewport(viewport_extent(width), viewport_extent(height))
                .content_extent(viewport_extent(width), content_height(items, height, state))
                .offset(0, offset_y)
                .child(file_tree_model::tree_view(items, selected_id, state)),
        )
    }

    #[must_use]
    pub fn content_height_with_state(
        items: &[FileTreeItem],
        viewport_height: u32,
        state: &FileTreeState,
    ) -> u32 {
        content_height(items, viewport_height, state)
    }

    #[must_use]
    pub fn hit_target_for_item_with_state(
        items: &[FileTreeItem],
        state: &FileTreeState,
        item_id: &str,
        scroll_offset_y: u32,
        viewport_width: u32,
    ) -> Option<FileTreeHitTarget> {
        let tree = file_tree_model::tree_view(items, "", state);
        let (row_index, node) = tree
            .items
            .iter()
            .enumerate()
            .find(|(_, node)| node.id == item_id)?;
        Some(hit_target_for_node(
            node,
            row_index.saturating_add(1),
            scroll_offset_y,
            viewport_width,
            tree_row_cursor(items, state),
        ))
    }
}

pub(super) fn hit_target_for_node(
    node: &TreeNode,
    row_index: usize,
    scroll_offset_y: u32,
    viewport_width: u32,
    cursor: UiCursor,
) -> FileTreeHitTarget {
    FileTreeHitTarget {
        item_id: node.id.clone(),
        rect: row_hit_rect(row_index, scroll_offset_y, viewport_width),
        cursor,
        action: action_for_node(node),
    }
}

pub(super) fn action_for_node(node: &TreeNode) -> FileTreeAction {
    match node.kind {
        TreeNodeKind::Directory => FileTreeAction::ToggleDirectory {
            directory_id: node.id.clone(),
        },
        TreeNodeKind::File => FileTreeAction::SelectFile {
            file_id: node.id.clone(),
        },
    }
}

pub(super) fn row_hit_rect(
    row_index: usize,
    scroll_offset_y: u32,
    viewport_width: u32,
) -> FileTreeHitRect {
    let row_top = (row_index as u32).saturating_mul(TreeView::row_height());
    visible_row_hit_rect(row_top, scroll_offset_y, viewport_width)
}

pub(super) fn visible_row_hit_rect(
    row_top: u32,
    scroll_offset_y: u32,
    viewport_width: u32,
) -> FileTreeHitRect {
    FileTreeHitRect {
        x: 0,
        y: row_top.saturating_sub(scroll_offset_y),
        width: viewport_extent(viewport_width),
        height: TreeView::row_height(),
    }
}

pub(super) fn tree_row_cursor(items: &[FileTreeItem], state: &FileTreeState) -> UiCursor {
    let tree = UiTree::new(file_tree_model::tree_view(items, "", state));
    tree.root().props().tree.row_cursor
}

pub(super) fn content_height(
    items: &[FileTreeItem],
    viewport_height: u32,
    state: &FileTreeState,
) -> u32 {
    file_tree_model::tree_view(items, "", state)
        .row_count()
        .try_into()
        .unwrap_or(u32::MAX)
        .saturating_mul(TreeView::row_height())
        .max(viewport_extent(viewport_height))
}

pub(super) fn viewport_extent(value: u32) -> u32 {
    value.max(MIN_VIEWPORT_EXTENT)
}
