use super::{
    ConsumerArtifactClipboardReceipt, ConsumerArtifactEvidence, ConsumerArtifactForwardingReceipt,
    ConsumerArtifactPlanError, ConsumerArtifactPlanExecutionError,
    EguiTextCommandSurfaceHostRootFrame, IssuedConsumerArtifactPlan, Path, PreparedStage,
};

impl IssuedConsumerArtifactPlan {
    /// Consumes one receipt only when it originated from this retained root.
    pub fn consume_forwarding_receipt_once(
        &self,
        receipt: ConsumerArtifactForwardingReceipt,
    ) -> Result<(), ConsumerArtifactPlanError> {
        let root_identity_fingerprint = self
            .receipt_root_identity_fingerprint
            .as_deref()
            .ok_or(ConsumerArtifactPlanError::ReceiptCrossBind)?;
        let (leaf, stage_id, root_revision) = self
            .issued_receipts
            .get(&receipt.fingerprint)
            .ok_or(ConsumerArtifactPlanError::ReceiptCrossBind)?;
        receipt.consume_once(root_identity_fingerprint, leaf, stage_id, *root_revision)
    }

    pub(super) fn capture_evidence(
        &mut self,
        frame: &EguiTextCommandSurfaceHostRootFrame,
        prepared: &PreparedStage,
        stage_id: &str,
        index: usize,
        clipboard_receipt: Option<ConsumerArtifactClipboardReceipt>,
        output_dir: &Path,
    ) -> Result<ConsumerArtifactEvidence, ConsumerArtifactPlanExecutionError> {
        let root_revision = self.root_revision + index as u64;
        let evidence = ConsumerArtifactEvidence::capture(
            frame,
            output_dir,
            stage_id,
            prepared.leaf.clone(),
            root_revision,
            self.issuance_nonce,
            self.unicode_evidence_options.clone(),
            clipboard_receipt,
        );
        let evidence = evidence?;
        self.receipt_root_identity_fingerprint =
            Some(evidence.receipt.root_identity_fingerprint.clone());
        Ok(evidence)
    }
}
