use super::query_history::{SearchQueryArrowKeyPolicy, SearchQueryHistoryDirection};

pub(super) use super::search_model::{
    SearchFilterValidity, SearchModePresentation, SearchResultMode, SearchResultProjection,
    SearchResultRow,
};

use serde::{Deserialize, Serialize};

use unicode_segmentation::UnicodeSegmentation;

/// host所有のトークン。KUCは比較するが、アプリケーション上の意味は解釈しない。
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KucDialogTarget(Vec<u8>);

/// 表示するcontrol名はすべてlocalizationのためhostから供給される。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KucDialogControls {
    pub cancel: String,
    pub select: String,
    pub search: String,
    pub include: String,
    pub exclude: String,
    pub clear_history: String,
    pub delete_history: String,
    pub empty: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileSelectionItem {
    pub target: KucDialogTarget,
    pub label: String,
    pub depth: u16,
    pub navigable: bool,
    pub selectable: bool,
    pub disabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileSelectionProjection {
    pub items: Vec<FileSelectionItem>,
    pub failure: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SelectionDialogProjection {
    File(FileSelectionProjection),
    Search(SearchResultProjection),
}

/// revision付きprojectionはdocument storageから独立して一つのretained rootに紐付く。
#[derive(Debug)]
pub struct SelectionDialogProjectionLease {
    pub(crate) revision: u64,
    pub(crate) title: String,
    pub(crate) controls: KucDialogControls,
    pub(crate) open: bool,
    pub(crate) disabled: bool,
    pub(crate) readonly: bool,
    pub(crate) projection: SelectionDialogProjection,
    pub(crate) query_arrow_policies:
        std::collections::HashMap<KucDialogTarget, SearchQueryArrowKeyPolicy>,
    pub(crate) search_mode_presentations:
        std::collections::HashMap<KucDialogTarget, SearchModePresentation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SelectionDialogOperation {
    ModeChanged {
        mode: KucDialogTarget,
    },
    QueryChanged {
        mode: KucDialogTarget,
        value: String,
    },
    QueryHistoryNavigated {
        mode: KucDialogTarget,
        target: Option<KucDialogTarget>,
        value: String,
        direction: SearchQueryHistoryDirection,
    },
    IncludeChanged {
        mode: KucDialogTarget,
        value: String,
    },
    ExcludeChanged {
        mode: KucDialogTarget,
        value: String,
    },
    OptionChanged {
        mode: KucDialogTarget,
        option: KucDialogTarget,
        selected: bool,
    },
    SearchRequested {
        mode: KucDialogTarget,
    },
    HistorySelected {
        mode: KucDialogTarget,
        target: KucDialogTarget,
    },
    HistoryDeleted {
        mode: KucDialogTarget,
        target: KucDialogTarget,
    },
    HistoryCleared {
        mode: KucDialogTarget,
    },
    ResultSelected {
        mode: KucDialogTarget,
        target: KucDialogTarget,
    },
    Navigated {
        target: KucDialogTarget,
    },
    FileSelected {
        target: KucDialogTarget,
    },
    Cancelled,
    Failed {
        message: String,
    },
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionDialogEvent {
    pub revision: u64,
    pub occurrence: u64,
    pub operation: SelectionDialogOperation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectionDialogProjectionError {
    Rendering(String),
    DuplicateTarget,
    MissingMode,
    InvalidHighlight,
    StaleRevision { current: u64, received: u64 },
}

#[path = "model/dialog_projection_selection.rs"]
mod dialog_projection_selection;
