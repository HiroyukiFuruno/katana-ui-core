use super::{
    ContextMenuPresentationItem, FileTree, FileTreeItem, FileTreeReadOnlyRow, FileTreeState,
    row_projection_fingerprint,
};

/// Host-controlled, opaque FileTree projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EguiFileTreeOptions {
    pub items: Vec<FileTreeItem>,
    pub selected_id: String,
    pub context_menu_items: Vec<ContextMenuPresentationItem>,
}

impl EguiFileTreeOptions {
    #[must_use]
    pub fn new(items: Vec<FileTreeItem>) -> Self {
        Self {
            items,
            selected_id: String::new(),
            context_menu_items: Vec::new(),
        }
    }

    #[must_use]
    pub fn selected(mut self, row_id: impl Into<String>) -> Self {
        self.selected_id = row_id.into();
        self
    }

    #[must_use]
    pub fn context_menu_items(mut self, items: Vec<ContextMenuPresentationItem>) -> Self {
        self.context_menu_items = items;
        self
    }
}

/// One generic context-menu operation selected for one opaque tree row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EguiFileTreeContextMenuSelection {
    pub row_id: String,
    pub item_id: String,
}

/// Typed events emitted by [`super::EguiFileTreeAdapter`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EguiFileTreeEvent {
    ContextMenuSelected(EguiFileTreeContextMenuSelection),
}

/// Output from a single retained FileTree frame.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EguiFileTreeOutput {
    pub events: Vec<EguiFileTreeEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OpenContextMenuTarget {
    pub(crate) row_id: String,
    pub(crate) projection_fingerprint: u64,
}

#[derive(Debug, Clone)]
pub(crate) struct FileTreeSnapshot {
    pub(crate) rows: Vec<FileTreeReadOnlyRow>,
}

impl FileTreeSnapshot {
    pub(crate) fn from_options(options: &EguiFileTreeOptions, state: &FileTreeState) -> Self {
        Self {
            rows: FileTree::read_only_rows_with_state(&options.items, &options.selected_id, state),
        }
    }

    pub(crate) fn contains_projection(&self, open: &OpenContextMenuTarget) -> bool {
        self.rows.iter().any(|row| {
            row.id == open.row_id && row_projection_fingerprint(row) == open.projection_fingerprint
        })
    }

    pub(crate) fn indexed_row(&self, row_id: &str) -> Option<(usize, &FileTreeReadOnlyRow)> {
        self.rows
            .iter()
            .enumerate()
            .find(|(_, row)| row.id == row_id)
    }
}
