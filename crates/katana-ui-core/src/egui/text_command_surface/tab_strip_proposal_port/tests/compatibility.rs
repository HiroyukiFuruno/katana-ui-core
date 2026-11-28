use super::super::{TabStripInlineRenameStarted, TabStripProposalBatch};

struct LegacyPort(Rc<Cell<usize>>);

impl TabStripProposalPort for LegacyPort {
    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        proposal.consume_for_port();
        self.0.set(self.0.get() + 1);
        Ok(())
    }
}

struct BatchPort(Rc<Cell<usize>>);

impl TabStripProposalPort for BatchPort {
    fn accepts_proposal_batches(&self) -> bool {
        true
    }

    fn forward_proposal_batch(
        &mut self,
        batch: TabStripProposalBatch,
    ) -> Result<(), TabStripProposalPortError> {
        self.0.set(self.0.get() + batch.len());
        Ok(())
    }

    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        proposal.consume_for_port();
        Ok(())
    }
}

#[test]
fn legacy_port_accepts_rename_start_receipt_without_forwarding_an_operation() {
    let forwarded = Rc::new(Cell::new(0));
    let mut handle = TabStripProposalPortHandle::new(LegacyPort(Rc::clone(&forwarded)));
    let receipt = TabStripInlineRenameStarted::new(
        TabStripGroupTarget::from_opaque_bytes(b"group"),
        TabStripCorrelation::from_opaque_bytes(b"correlation"),
    );

    assert_eq!(Ok(()), handle.forward_inline_rename_started(receipt));
    assert_eq!(0, forwarded.get());
    assert_eq!(Ok(()), handle.forward_once(select(1)));
    assert_eq!(1, forwarded.get());
}

#[test]
fn batch_nonce_admission_is_atomic_for_opted_in_ports() {
    let delivered = Rc::new(Cell::new(0));
    let mut handle = TabStripProposalPortHandle::new(BatchPort(Rc::clone(&delivered)));
    assert!(handle.accepts_proposal_batches());
    assert_eq!(
        Ok(()),
        handle.forward_batch_once(TabStripProposalBatch::new(vec![select(7), select(8)]))
    );
    assert_eq!(2, delivered.get());
    assert_eq!(
        Err(TabStripProposalPortError::Duplicate),
        handle.forward_batch_once(TabStripProposalBatch::new(vec![select(8), select(9)]))
    );
    assert_eq!(2, delivered.get());
    assert_eq!(Ok(()), handle.forward_once(select(9)));
}
