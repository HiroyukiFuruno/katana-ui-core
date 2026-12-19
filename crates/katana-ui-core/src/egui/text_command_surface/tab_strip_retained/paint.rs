mod group_interaction;

use super::{
    TAB_GAP_PX, TabStripDropCandidate, TabStripDropCandidateKind, TabStripGroupDescriptor,
    TabStripLabelInteraction, TabStripLabelRenderRequest, TabStripOverlayState,
    TabStripPaintOperation, TabStripRetainedError, TabStripRetainedState, TabStripTabDescriptor,
    TabStripTrailingControl,
};

#[cfg(test)]
#[path = "paint_tests.rs"]
mod tests;

#[path = "paint/tab.rs"]
mod tab;

#[path = "paint/render_group.rs"]
mod render_group;
