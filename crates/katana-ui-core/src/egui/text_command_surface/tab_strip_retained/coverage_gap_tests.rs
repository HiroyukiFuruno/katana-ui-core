use super::tab_strip_projection_lease::{
    TabStripCorrelation, TabStripGroupCapabilities, TabStripGroupPopupPresentation,
};

use super::tab_strip_proposal_port::{
    TabStripInlineRenameStarted, TabStripProposalPort, TabStripProposalPortError,
};

use super::*;

use std::num::NonZeroUsize;

#[derive(Default)]
struct Seen {
    starts: Vec<TabStripGroupTarget>,
    proposals: usize,
}

struct Port(Rc<RefCell<Seen>>);

struct RejectingRenamePort;

#[test]
fn discarded_change_never_restores_a_replaced_or_nonrenamable_target() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"target");
    let corr = TabStripCorrelation::from_opaque_bytes(b"correlation");
    let mut state = state(TabStripProjection::new(1, corr.clone()).group(group(&target, true)));
    let seen = Rc::new(RefCell::new(Seen::default()));
    let port = TabStripProposalPortHandle::new(Port(Rc::clone(&seen)));
    let context = egui::Context::default();
    context.options_mut(|options| options.max_passes = NonZeroUsize::new(2).expect("passes"));
    let mut first = true;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        if first {
            first = false;
            let commit = pass_commit::TabStripPassCommit::committed();
            commit.watch(ui.ctx());
            state.pending_rename_changes = Some(TabStripPendingRenameChanges {
                target: target.clone(),
                correlation: corr.clone(),
                port: port.clone(),
                commit,
                names: vec![TabStripText::new("changed")],
                before: Some(popup()),
            });
            state.projection =
                TabStripProjection::new(2, corr.clone()).group(group(&target, false));
            ui.ctx().request_discard("replace group capability");
        } else {
            state.flush_rename_changes().expect("discarded change");
            assert!(matches!(state.overlay, TabStripOverlayState::Closed));
        }
    });
    output.textures_delta.clear();
    assert!(!first);
    assert!(state.pending_rename_changes.is_none());
    assert_eq!(seen.borrow().proposals, 0);
}

#[test]
fn requested_rename_preserves_another_groups_consumed_receipt() {
    let first = TabStripGroupTarget::from_opaque_bytes(b"first");
    let other = TabStripGroupTarget::from_opaque_bytes(b"other");
    let mut state = state(
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
            .group(group(&first, true)),
    );
    let seen = Rc::new(RefCell::new(Seen::default()));
    state.port = Some(TabStripProposalPortHandle::new(Port(Rc::clone(&seen))));
    state.inline_rename_consumed.push(other.clone());
    let context = egui::Context::default();
    for _ in 0..2 {
        let mut draft = TabStripRenameDraft::new("Group", "Name");
        draft.requested_start = true;
        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            state
                .render_group_popup_prefix(
                    ui,
                    "root-group-0",
                    egui::Pos2::ZERO,
                    &group(&first, true),
                    Some(Box::new(draft.clone())),
                )
                .expect("popup");
        });
        output.textures_delta.clear();
    }
    assert!(state.inline_rename_consumed.contains(&first));
    assert!(state.inline_rename_consumed.contains(&other));
    assert_eq!(state.inline_rename_consumed.len(), 2);
    assert!(state.pending_rename_start.is_some());
    state.flush_rename_start().expect("accepted start");
    assert_eq!(seen.borrow().starts, vec![first]);
}

#[test]
fn requested_rename_without_port_keeps_existing_consumed_receipts_without_a_pending_start() {
    let first = TabStripGroupTarget::from_opaque_bytes(b"first");
    let other = TabStripGroupTarget::from_opaque_bytes(b"other");
    let mut state = state(
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
            .group(group(&first, true)),
    );
    state.port = None;
    state.inline_rename_consumed = vec![other.clone(), first.clone()];
    let context = egui::Context::default();
    for _ in 0..2 {
        let mut draft = TabStripRenameDraft::new("Group", "Name");
        draft.requested_start = true;
        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            state
                .render_group_popup_prefix(
                    ui,
                    "root-group-0",
                    egui::Pos2::ZERO,
                    &group(&first, true),
                    Some(Box::new(draft.clone())),
                )
                .expect("visible group editor");
        });
        output.textures_delta.clear();
    }
    assert_eq!(state.inline_rename_consumed, vec![other, first]);
    assert!(state.pending_rename_start.is_none());
}

#[path = "coverage_gap_tests/rename_delivery.rs"]
mod rename_delivery;

#[cfg(test)]
#[path = "proposal_batch_tests.rs"]
mod proposal_batch_tests;

#[path = "coverage_gap_tests/group_port_rename.rs"]
mod group_port_rename;
use group_port_rename::{group, popup, state};
