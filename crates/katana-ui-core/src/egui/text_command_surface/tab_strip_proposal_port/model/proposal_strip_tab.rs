use super::{
    TabStripCorrelation, TabStripProposal, TabStripProposalBatch, TabStripProposalOperation,
    TabStripProposalOrigin,
};
#[cfg(test)]
use super::{TabStripProposalOperationClass, TabStripTabPlacement};

impl TabStripProposalBatch {
    pub fn new(proposals: Vec<TabStripProposal>) -> Self {
        Self { proposals }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.proposals.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.proposals.is_empty()
    }

    /// hostの優先規則で採用する操作を選ぶため、batchを消費して返す。
    pub fn into_proposals(self) -> Vec<TabStripProposal> {
        self.proposals
    }
}

impl TabStripProposal {
    pub const fn new(
        nonce: u64,
        correlation: TabStripCorrelation,
        operation: TabStripProposalOperation,
    ) -> Self {
        Self {
            nonce,
            correlation,
            operation,
            origin: None,
        }
    }

    /// 明示された起点を付ける。従来の constructor は None を返す。
    #[must_use]
    pub const fn with_origin(mut self, origin: TabStripProposalOrigin) -> Self {
        self.origin = Some(origin);
        self
    }

    #[must_use]
    pub const fn origin(&self) -> Option<TabStripProposalOrigin> {
        self.origin
    }

    pub const fn nonce(&self) -> u64 {
        self.nonce
    }

    /// payloadを公開せず、hostが発行したcorrelationと照合できる値を返す。
    pub fn correlation(&self) -> TabStripCorrelation {
        TabStripCorrelation::from_opaque_bytes(self.correlation.payload.to_vec())
    }

    /// proposalを消費してhostへ型付き操作を渡す。KUCは対象のアプリ固有の意味を解釈しない。
    pub fn into_operation(self) -> TabStripProposalOperation {
        self.operation
    }

    pub fn consume_for_port(self) {
        /* WHY: 操作とopaque targetは所有値であり、読み返さず破棄するだけで消費が完了する。 */
        drop(self);
    }

    #[cfg(test)]
    pub(crate) const fn navigation_direction_for_test(&self) -> Option<bool> {
        match self.operation {
            TabStripProposalOperation::SelectPrevious => Some(true),
            TabStripProposalOperation::SelectNext => Some(false),
            _ => None,
        }
    }

    #[cfg(test)]
    pub(crate) const fn group_collapsed_for_test(&self) -> Option<bool> {
        match self.operation {
            TabStripProposalOperation::SetGroupCollapsed { collapsed, .. } => Some(collapsed),
            _ => None,
        }
    }

    #[cfg(test)]
    pub(crate) const fn operation_class_for_test(&self) -> TabStripProposalOperationClass {
        match self.operation {
            TabStripProposalOperation::RequestClose(_) => {
                TabStripProposalOperationClass::RequestClose
            }
            TabStripProposalOperation::SetPinned { pinned: false, .. } => {
                TabStripProposalOperationClass::Unpin
            }
            TabStripProposalOperation::RenameGroup { .. } => {
                TabStripProposalOperationClass::RenameGroup
            }
            TabStripProposalOperation::RecolorGroup { .. } => {
                TabStripProposalOperationClass::RecolorGroup
            }
            TabStripProposalOperation::StartDrag(_) => TabStripProposalOperationClass::StartDrag,
            TabStripProposalOperation::FinishDrag {
                destination: Some(TabStripTabPlacement::Before(_)),
                ..
            } => TabStripProposalOperationClass::FinishDragBefore,
            TabStripProposalOperation::FinishDrag {
                destination: Some(TabStripTabPlacement::After(_)),
                ..
            } => TabStripProposalOperationClass::FinishDragAfter,
            TabStripProposalOperation::FinishDrag {
                destination: Some(TabStripTabPlacement::InGroup(_)),
                ..
            } => TabStripProposalOperationClass::FinishDragInGroup,
            TabStripProposalOperation::FinishDrag {
                destination: Some(TabStripTabPlacement::EndOfStrip),
                ..
            } => TabStripProposalOperationClass::FinishDragAtEnd,
            TabStripProposalOperation::FinishDrag {
                destination: None, ..
            } => TabStripProposalOperationClass::FinishDragWithoutDestination,
            TabStripProposalOperation::CancelDrag => TabStripProposalOperationClass::CancelDrag,
            _ => TabStripProposalOperationClass::Other,
        }
    }
}
