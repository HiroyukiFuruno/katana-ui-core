use super::{
    ConsumerArtifactClipboardReceipt, ConsumerArtifactForwardingReceipt, ConsumerArtifactLeafId,
    ConsumerArtifactPlanError, ConsumerArtifactPlanExecutionError,
};
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucUnicodeColorGlyphEvidenceOptions,
};

/// Stage evidence that excludes host targets and token bytes while publishing Unicode observations.
pub struct ConsumerArtifactEvidence {
    pub(super) stage_id: String,
    pub(super) leaf: ConsumerArtifactLeafId,
    pub(super) root_revision: u64,
    pub(super) png_sha256: String,
    pub(super) pixel_hash: String,
    pub(super) root_record_hash: String,
    pub(super) accesskit_snapshot_hash: String,
    pub(super) unicode_evidence_hash: String,
    pub(super) unicode_evidence_json: Vec<u8>,
    pub(super) clipboard_receipt: Option<ConsumerArtifactClipboardReceipt>,
    pub(super) receipt: ConsumerArtifactForwardingReceipt,
}

struct CapturedStageEvidence {
    artifact: crate::egui::FullRootArtifact,
    stage_id: String,
    leaf: ConsumerArtifactLeafId,
    root_revision: u64,
    root_identity_fingerprint: String,
    receipt_fingerprint: String,
    unicode_evidence_json: Vec<u8>,
    unicode_evidence_hash: String,
    clipboard_receipt: Option<ConsumerArtifactClipboardReceipt>,
}

impl ConsumerArtifactEvidence {
    pub(super) fn capture(
        frame: &EguiTextCommandSurfaceHostRootFrame,
        output_dir: &std::path::Path,
        stage_id: &str,
        leaf: ConsumerArtifactLeafId,
        root_revision: u64,
        issuance_nonce: u64,
        unicode_evidence_options: KucUnicodeColorGlyphEvidenceOptions,
        clipboard_receipt: Option<ConsumerArtifactClipboardReceipt>,
    ) -> Result<Self, ConsumerArtifactPlanExecutionError> {
        let artifact = Self::capture_artifact(frame, output_dir, stage_id)?;
        let root_identity_fingerprint =
            super::support::sha256(frame.record().identity().as_bytes());
        let receipt_fingerprint = Self::receipt_fingerprint(
            issuance_nonce,
            &root_identity_fingerprint,
            &leaf,
            stage_id,
            frame.record().record_hash(),
        );
        let (unicode_evidence_json, unicode_evidence_hash) = Self::capture_unicode_evidence(
            unicode_evidence_options,
            frame,
            stage_id,
            &leaf,
            root_revision,
            &receipt_fingerprint,
        )?;
        Ok(Self::from_captured(
            CapturedStageEvidence {
                artifact,
                stage_id: stage_id.to_owned(),
                leaf,
                root_revision,
                root_identity_fingerprint,
                receipt_fingerprint,
                unicode_evidence_json,
                unicode_evidence_hash,
                clipboard_receipt,
            },
            frame,
        ))
    }

    fn capture_unicode_evidence(
        options: KucUnicodeColorGlyphEvidenceOptions,
        frame: &EguiTextCommandSurfaceHostRootFrame,
        stage_id: &str,
        leaf: &ConsumerArtifactLeafId,
        root_revision: u64,
        receipt_fingerprint: &str,
    ) -> Result<(Vec<u8>, String), ConsumerArtifactPlanExecutionError> {
        let unicode_json = super::unicode_evidence::capture_unicode_evidence_typed(options)?;
        let unicode_hash = super::unicode_evidence::bind_unicode_evidence(
            &unicode_json,
            stage_id,
            leaf,
            root_revision,
            frame.record().record_hash(),
            frame.record().accessibility_snapshot_hash(),
            receipt_fingerprint,
        );
        Ok((unicode_json, unicode_hash))
    }

    fn from_captured(
        captured: CapturedStageEvidence,
        frame: &EguiTextCommandSurfaceHostRootFrame,
    ) -> Self {
        Self {
            stage_id: captured.stage_id.clone(),
            leaf: captured.leaf.clone(),
            root_revision: captured.root_revision,
            png_sha256: captured.artifact.png_sha256().to_owned(),
            pixel_hash: captured.artifact.pixel_hash().to_owned(),
            root_record_hash: captured.artifact.root_record_hash().to_owned(),
            accesskit_snapshot_hash: frame.record().accessibility_snapshot_hash().to_owned(),
            unicode_evidence_hash: captured.unicode_evidence_hash,
            unicode_evidence_json: captured.unicode_evidence_json,
            clipboard_receipt: captured.clipboard_receipt,
            receipt: ConsumerArtifactForwardingReceipt {
                leaf: captured.leaf,
                stage_id: captured.stage_id,
                root_revision: captured.root_revision,
                root_identity_fingerprint: captured.root_identity_fingerprint,
                consumed: false,
                fingerprint: captured.receipt_fingerprint,
            },
        }
    }

    fn capture_artifact(
        frame: &EguiTextCommandSurfaceHostRootFrame,
        output_dir: &std::path::Path,
        stage_id: &str,
    ) -> Result<crate::egui::FullRootArtifact, ConsumerArtifactPlanError> {
        let receipt = super::support::write_stage_artifact(frame, output_dir, stage_id)?;
        let artifact = receipt.artifact().clone();
        super::support::validate_decoded_png(&artifact)?;
        Ok(artifact)
    }

    fn receipt_fingerprint(
        issuance_nonce: u64,
        root_identity_fingerprint: &str,
        leaf: &ConsumerArtifactLeafId,
        stage_id: &str,
        root_record_hash: &str,
    ) -> String {
        super::support::sha256(
            format!(
                "{issuance_nonce}:{root_identity_fingerprint}:{}:{stage_id}:{root_record_hash}",
                leaf.0
            )
            .as_bytes(),
        )
    }

    #[must_use]
    pub fn stage_id(&self) -> &str {
        &self.stage_id
    }
    #[must_use]
    pub fn leaf(&self) -> &ConsumerArtifactLeafId {
        &self.leaf
    }
    #[must_use]
    pub const fn root_revision(&self) -> u64 {
        self.root_revision
    }
    #[must_use]
    pub fn png_sha256(&self) -> &str {
        &self.png_sha256
    }
    #[must_use]
    pub fn pixel_hash(&self) -> &str {
        &self.pixel_hash
    }
    #[must_use]
    pub fn root_record_hash(&self) -> &str {
        &self.root_record_hash
    }
    #[must_use]
    pub fn accesskit_snapshot_hash(&self) -> &str {
        &self.accesskit_snapshot_hash
    }
    #[must_use]
    pub fn unicode_evidence_hash(&self) -> &str {
        &self.unicode_evidence_hash
    }
    #[must_use]
    pub fn unicode_evidence_json(&self) -> &[u8] {
        &self.unicode_evidence_json
    }
    #[must_use]
    pub fn clipboard_receipt(&self) -> Option<&ConsumerArtifactClipboardReceipt> {
        self.clipboard_receipt.as_ref()
    }
    pub fn into_forwarding_receipt(self) -> ConsumerArtifactForwardingReceipt {
        self.receipt
    }
}
