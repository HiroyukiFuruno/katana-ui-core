use crate::text_surface::TextSurfaceUiSelection;
use std::sync::{Arc, atomic::AtomicBool};

/// 不透明なUI observationを取得したinput境界。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KucUiSelectionPhase {
    BeforeInput,
    AfterInput,
}

/// availabilityは保存したUI stateの等価性とは独立している。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KucUiSelectionAvailability {
    FocusedEditable,
    Unfocused,
    Readonly,
    Disabled,
    Hidden,
    Composing,
    Provisional,
}

/// 再利用可能な不透明UI state。document内容とroot bindingはvalidation metadataである。
/// 等価性では方向、wrap affinity、縦移動で希望するcolumnを比較する。
#[derive(Clone)]
pub struct KucUiSelectionSnapshot {
    pub(super) commit: super::super::selection_commit::SelectionCommit,
    pub(super) root: Arc<()>,
    pub(super) document: Arc<str>,
    pub(super) document_identity: crate::render_model::UiStateId,
    pub(super) state: TextSurfaceUiSelection,
}

#[derive(Debug)]
pub struct KucUiSelectionRestoreRequest {
    pub(super) snapshot: KucUiSelectionSnapshot,
    pub(super) applied: AtomicBool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KucUiSelectionRestoreError {
    DifferentRoot,
    DifferentDocument,
    DuplicateRequest,
    Unavailable(KucUiSelectionAvailability),
}

/// 一つのobservation。provisionalまたはdiscardされたpassは再利用可能なsnapshotを生成しない。
#[derive(Debug, Clone)]
pub struct KucUiSelectionObservation {
    pub(super) frame_number: u64,
    pub(super) phase: KucUiSelectionPhase,
    pub(super) availability: KucUiSelectionAvailability,
    pub(super) snapshot: Option<KucUiSelectionSnapshot>,
}
