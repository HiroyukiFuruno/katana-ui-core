use super::super::tab_strip_projection_lease::{
    TabStripCorrelation, TabStripGroupTarget, TabStripSwatchTarget, TabStripTabTarget, TabStripText,
};

/// 添字を公開せず、opaque targetでタブの移動先を表す。
pub enum TabStripTabPlacement {
    Before(TabStripTabTarget),
    After(TabStripTabTarget),
    InGroup(TabStripGroupTarget),
    EndOfStrip,
    NewGroup,
}

/// 添字を公開せず、opaque targetでグループの移動先を表す。
pub enum TabStripGroupPlacement {
    Before(TabStripGroupTarget),
    After(TabStripGroupTarget),
    EndOfStrip,
}

/// hostが対象と確定値を処理する型付き操作通知。
pub enum TabStripProposalOperation {
    SelectTab(TabStripTabTarget),
    SelectPrevious,
    SelectNext,
    OpenOverflow,
    RequestClose(TabStripTabTarget),
    ConfirmClose(TabStripTabTarget),
    CloseOthers(TabStripTabTarget),
    CloseAll,
    CloseToLeft(TabStripTabTarget),
    CloseToRight(TabStripTabTarget),
    RestoreClosed,
    SetPinned {
        tab: TabStripTabTarget,
        pinned: bool,
    },
    CreateGroup(TabStripTabTarget),
    MoveTabToGroup {
        tab: TabStripTabTarget,
        group: TabStripGroupTarget,
    },
    RemoveFromGroup(TabStripTabTarget),
    SetGroupCollapsed {
        group: TabStripGroupTarget,
        collapsed: bool,
    },
    RenameGroup {
        group: TabStripGroupTarget,
        name: TabStripText,
    },
    RecolorGroup {
        group: TabStripGroupTarget,
        swatch: TabStripSwatchTarget,
    },
    Ungroup(TabStripGroupTarget),
    CloseGroup(TabStripGroupTarget),
    ReorderTab {
        source: TabStripTabTarget,
        destination: TabStripTabPlacement,
    },
    ReorderGroup {
        source: TabStripGroupTarget,
        destination: TabStripGroupPlacement,
    },
    StartDrag(TabStripTabTarget),
    FinishDrag {
        committed: bool,
        destination: Option<TabStripTabPlacement>,
    },
    CancelDrag,
    HoverCollapsedGroup {
        group: TabStripGroupTarget,
    },
}

/// 操作を発行した UI の種類。位置やラベルは公開しない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabStripProposalOrigin {
    TabBody,
    TrailingControl,
    ContextMenu,
    Navigation,
    GroupHeader,
    GroupPopup,
    DragTerminal,
}

/// KUCのroute解決後に発行され、hostへ一度だけ渡される操作。
pub struct TabStripProposal {
    nonce: u64,
    correlation: TabStripCorrelation,
    operation: TabStripProposalOperation,
    origin: Option<TabStripProposalOrigin>,
}

/// 同一確定passで生じた関連操作を、hostが一度だけ仲裁するための通知単位。
///
/// 既定のproposal配送は従来どおり個別であり、batchを明示的にopt-inした
/// proposal portだけがこの型を受け取る。操作の意味や優先順位はhostが決める。
pub struct TabStripProposalBatch {
    proposals: Vec<TabStripProposal>,
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TabStripProposalOperationClass {
    RequestClose,
    Unpin,
    RenameGroup,
    RecolorGroup,
    StartDrag,
    FinishDragBefore,
    FinishDragAfter,
    FinishDragInGroup,
    FinishDragAtEnd,
    FinishDragWithoutDestination,
    CancelDrag,
    Other,
}

#[path = "model/proposal_strip_tab.rs"]
mod proposal_strip_tab;
