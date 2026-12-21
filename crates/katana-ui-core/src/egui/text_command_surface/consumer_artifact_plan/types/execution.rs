use super::execution_frame::forward_stage_events;

use super::stage_interactions::{apply_clipboard_stage, render_stage};

use super::support::{cleanup_stage_output, map_root_error, preflight_output, write_manifest};

use super::{
    ConsumerArtifactClipboardPort, ConsumerArtifactClipboardReceipt, ConsumerArtifactEvidence,
    ConsumerArtifactForwardingReceipt, ConsumerArtifactLeafId, ConsumerArtifactPlanError,
    ConsumerArtifactPlanExecutionError, ConsumerArtifactStageBinding,
    EguiTextCommandSurfaceHostRoot,
};

use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucUnicodeColorGlyphEvidenceOptions,
};

use std::collections::BTreeMap;

use std::path::Path;

/// Issued stages retain one KUC root and can only run in their KUC-defined order.
pub struct IssuedConsumerArtifactPlan {
    pub(super) root: EguiTextCommandSurfaceHostRoot,
    pub(super) bindings: Vec<ConsumerArtifactStageBinding>,
    pub(super) unicode_evidence_options: KucUnicodeColorGlyphEvidenceOptions,
    pub(super) next_stage: usize,
    pub(super) prepared_stage: Option<usize>,
    pub(super) failed_stage: Option<usize>,
    pub(super) root_revision: u64,
    pub(super) receipt_root_identity_fingerprint: Option<String>,
    pub(super) issuance_nonce: u64,
    pub(super) issued_receipts: BTreeMap<String, (ConsumerArtifactLeafId, String, u64)>,
}

pub(super) struct PreparedStage {
    interaction: super::GenericInteractionClass,
    pub(super) leaf: ConsumerArtifactLeafId,
    action_target: String,
    search_navigation_key: Option<super::ConsumerArtifactSearchNavigationKey>,
    clipboard_operation: Option<super::ConsumerArtifactClipboardOperation>,
}

#[cfg(test)]
#[path = "execution/tests.rs"]
mod tests;

#[path = "execution/consume_forwarding_receipt_once.rs"]
mod consume_forwarding_receipt_once;

#[path = "execution/execute_next_stage.rs"]
mod execute_next_stage;

impl PreparedStage {
    pub(super) fn diagnostics_scope_identity(&self) -> Option<String> {
        (self.interaction == super::GenericInteractionClass::DiagnosticsScopeActivation).then(
            || crate::egui::diagnostics_list::DiagnosticsTargetIdentity::scope(&self.action_target),
        )
    }
}
