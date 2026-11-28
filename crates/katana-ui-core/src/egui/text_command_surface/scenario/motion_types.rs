use super::{
    DropdownMotionTransition, FindMotionTransition, FullTextCommandSurfaceRawInputStage,
    FullTextCommandSurfaceScenarioId, KucInteractionLocatorError, KucOpaqueMotionContinuationError,
    KucSearchTraceContinuationError, KucTextSelectionContinuationError, SelectionMotionTransition,
};

/// An opaque KUC-owned frame in the full-surface motion catalogue.
#[derive(Clone)]
pub struct FullTextCommandSurfaceMotionFrame {
    pub(super) scenario_id: FullTextCommandSurfaceScenarioId,
    pub(super) stage: FullTextCommandSurfaceRawInputStage,
    pub(super) provenance_id: String,
    pub(super) selection_transition: SelectionMotionTransition,
    pub(super) find_transition: FindMotionTransition,
    pub(super) dropdown_transition: DropdownMotionTransition,
}

/// A complete KUC-owned motion catalogue for the generic full-surface root.
#[derive(Debug)]
pub struct FullTextCommandSurfaceMotionPlan {
    pub(super) frames: Vec<FullTextCommandSurfaceMotionFrame>,
}

/// Errors while issuing a KUC-owned motion plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FullTextCommandSurfaceMotionPlanError {
    IncompleteCatalogue { requested: usize, minimum: usize },
    MissingContinuation,
    UnexpectedContinuation,
    InvalidTransition,
    Selection(KucTextSelectionContinuationError),
    Search(KucSearchTraceContinuationError),
    Dropdown(KucInteractionLocatorError),
    Continuation(KucOpaqueMotionContinuationError),
}
