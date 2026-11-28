use super::*;
use crate::egui::text_command_surface::tab_strip_proposal_port::TabStripProposalBatch;
use std::cell::Cell;

struct BatchCounter(Rc<Cell<usize>>);
impl TabStripProposalPort for BatchCounter {
    fn accepts_proposal_batches(&self) -> bool {
        true
    }
    fn forward_proposal(&mut self, _: TabStripProposal) -> Result<(), TabStripProposalPortError> {
        self.0.set(self.0.get() + 1);
        Ok(())
    }
    fn forward_proposal_batch(
        &mut self,
        _: TabStripProposalBatch,
    ) -> Result<(), TabStripProposalPortError> {
        self.0.set(self.0.get() + 1);
        Ok(())
    }
}

fn pending_batch(
    correlation: TabStripCorrelation,
    port: TabStripProposalPortHandle,
    commit: pass_commit::TabStripPassCommit,
    operation: TabStripProposalOperation,
) -> TabStripPendingProposalBatch {
    TabStripPendingProposalBatch {
        correlation,
        port,
        commit,
        operations: vec![operation],
    }
}

#[test]
fn proposal_batch_waits_for_commit_and_never_forwards_a_discarded_pass() {
    let correlation = TabStripCorrelation::from_opaque_bytes(b"batch");
    let mut retained = state(TabStripProjection::new(1, correlation.clone()));
    let calls = Rc::new(Cell::new(0));
    let port = TabStripProposalPortHandle::new(BatchCounter(calls.clone()));
    let context = egui::Context::default();
    context.options_mut(|o| o.max_passes = NonZeroUsize::new(2).expect("passes"));
    let mut first = true;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        if first {
            first = false;
            let commit = pass_commit::TabStripPassCommit::committed();
            commit.watch(ui.ctx());
            retained.pending_proposal_batch = Some(pending_batch(
                correlation.clone(),
                port.clone(),
                commit,
                TabStripProposalOperation::SelectNext,
            ));
            retained.flush_proposal_batch().expect("pending batch");
            assert!(retained.pending_proposal_batch.is_some());
            ui.ctx()
                .request_discard("batch must not escape a discarded pass");
        } else {
            retained.flush_proposal_batch().expect("discarded batch");
            assert!(retained.pending_proposal_batch.is_none());
        }
    });
    output.textures_delta.clear();
    assert!(!first);
    assert_eq!(calls.get(), 0);
}

#[test]
fn proposal_batch_rejects_stale_correlation_and_non_popup_operations() {
    let correlation = TabStripCorrelation::from_opaque_bytes(b"batch");
    let target = TabStripGroupTarget::from_opaque_bytes(b"group");
    let mut retained =
        state(TabStripProjection::new(1, correlation.clone()).group(group(&target, true)));
    let calls = Rc::new(Cell::new(0));
    let port = TabStripProposalPortHandle::new(BatchCounter(calls.clone()));
    for (current, operation) in [
        (
            TabStripCorrelation::from_opaque_bytes(b"stale"),
            TabStripProposalOperation::RenameGroup {
                group: target.clone(),
                name: TabStripText::new("new name"),
            },
        ),
        (correlation.clone(), TabStripProposalOperation::SelectNext),
    ] {
        retained.pending_proposal_batch = Some(pending_batch(
            current,
            port.clone(),
            pass_commit::TabStripPassCommit::committed(),
            operation,
        ));
        retained
            .flush_proposal_batch()
            .expect("invalid batch closes without forwarding");
        assert!(retained.pending_proposal_batch.is_none());
        assert_eq!(calls.get(), 0);
    }
    retained.pending_proposal_batch = Some(pending_batch(
        correlation,
        port,
        pass_commit::TabStripPassCommit::committed(),
        TabStripProposalOperation::RenameGroup {
            group: target,
            name: TabStripText::new("accepted"),
        },
    ));
    retained
        .flush_proposal_batch()
        .expect("valid batch forwards");
    assert_eq!(calls.get(), 1);
}
