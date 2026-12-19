use super::drag_feedback::TabStripDragFeedback;

use super::{
    DROP_LEFT_RATIO, DROP_RIGHT_RATIO, TAB_GAP_PX, TabStripDragState, TabStripDropCandidateKind,
    TabStripPaintOperation, TabStripProposalOperation, TabStripResolvedDrop, TabStripRetainedError,
    TabStripRetainedState, TabStripTabDescriptor, TabStripTabPlacement, TabStripTabTarget,
    TabStripText,
};

#[path = "tab_drag/paint_tab_drag_feedback.rs"]
mod paint_tab_drag_feedback;

#[path = "tab_drag/tab_drag_resolve.rs"]
mod tab_drag_resolve;
