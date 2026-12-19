use super::super::support::ui_rect;

use super::super::tab_strip_proposal_port::{
    TabStripProposalOperationClass, TabStripProposalPort, TabStripProposalPortError,
    TabStripProposalPortHandle,
};

use super::super::{TabStripDragState, TabStripDropCandidate, TabStripDropCandidateKind};

use super::*;

use crate::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupDescriptor, TabStripGroupTarget, TabStripProjection,
    TabStripProjectionLease, TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabPlacement,
    TabStripTabTarget, TabStripText,
};

use std::cell::RefCell;

use std::sync::Arc;

const DROP_CANDIDATE_WIDTH_PX: f32 = 20.0;

const DROP_CANDIDATE_HEIGHT_PX: f32 = 10.0;

const DROP_STRIP_HEIGHT_PX: f32 = 20.0;

const DROP_STRIP_WIDTH_PX: f32 = 100.0;

const DROP_WIDE_STRIP_WIDTH_PX: f32 = 200.0;

const DROP_POINTER_Y_PX: f32 = 5.0;

const DROP_END_POINTER_X_PX: f32 = 110.0;

#[path = "interaction_tests/disabled_capture.rs"]
mod disabled_capture;

#[path = "interaction_tests/drag_failure.rs"]
mod drag_failure;

#[path = "interaction_tests/drop_and_drag.rs"]
mod drop_and_drag;

#[path = "interaction_tests/group_drag.rs"]
mod group_drag;

#[path = "interaction_tests/pointer_release.rs"]
mod pointer_release;

struct CountingPort;

impl TabStripProposalPort for CountingPort {
    fn forward_proposal(
        &mut self,
        proposal: crate::egui::text_command_surface::tab_strip_proposal_port::TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        let _ = proposal.nonce();
        Ok(())
    }
}

struct RecordingPort {
    operations: std::rc::Rc<RefCell<Vec<TabStripProposalOperationClass>>>,
}

fn retained_tab_drag(
    source: TabStripTabTarget,
    label: &str,
    pointer: egui::Pos2,
) -> TabStripDragState {
    TabStripDragState {
        center_offset_x: 0.0,
        ghost_width: 0.0,
        source,
        origin: None,
        label: TabStripText::new(label),
        pointer,
    }
}

impl RecordingPort {
    fn new(operations: std::rc::Rc<RefCell<Vec<TabStripProposalOperationClass>>>) -> Self {
        Self { operations }
    }
}

impl TabStripProposalPort for RecordingPort {
    fn forward_proposal(
        &mut self,
        proposal: crate::egui::text_command_surface::tab_strip_proposal_port::TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        self.operations
            .borrow_mut()
            .push(proposal.operation_class_for_test());
        Ok(())
    }
}

#[test]
fn resolve_tab_drag_returns_without_error_when_no_active_drag() {
    let mut state = build_state_with_projection(TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"corr"),
    ));
    let context = egui::Context::default();
    let mut operations = Vec::new();
    let mut platform_output = context.run_ui(egui::RawInput::default(), |ui| {
        state
            .resolve_tab_drag(
                ui,
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 20.0)),
                false,
                &mut operations,
            )
            .expect("no drag should be a no-op");
    });
    platform_output.textures_delta.clear();

    assert!(!state.drag_release_pending);
    assert!(state.drag.is_none());
    assert!(operations.is_empty());
}

#[test]
fn resolve_tab_drop_skips_same_target_candidate() {
    let target = TabStripTabTarget::from_opaque_bytes(b"source");
    let mut state = build_state_with_projection(TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"corr"),
    ));
    state.drag_candidates.push(TabStripDropCandidate {
        bounds: egui::Rect::from_min_size(egui::pos2(10.0, 0.0), egui::vec2(20.0, 10.0)),
        kind: TabStripDropCandidateKind::Tab(target.copy_for_route()),
    });

    assert!(
        state
            .resolve_tab_drop(
                egui::pos2(12.0, 5.0),
                &target,
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 20.0)),
                true
            )
            .is_none()
    );
}

#[path = "interaction_tests/closed_fail_state.rs"]
mod closed_fail_state;
use closed_fail_state::build_state_with_projection;
