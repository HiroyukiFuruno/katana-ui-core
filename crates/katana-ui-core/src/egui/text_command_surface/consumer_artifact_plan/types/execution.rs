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

struct PreparedStage {
    interaction: super::GenericInteractionClass,
    leaf: ConsumerArtifactLeafId,
    action_target: String,
    search_navigation_key: Option<super::ConsumerArtifactSearchNavigationKey>,
    clipboard_operation: Option<super::ConsumerArtifactClipboardOperation>,
}

impl IssuedConsumerArtifactPlan {
    #[must_use]
    pub fn remaining_stage_count(&self) -> usize {
        self.bindings.len().saturating_sub(self.next_stage)
    }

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

    pub fn execute_next(
        &mut self,
        context: &egui::Context,
        output_dir: &Path,
    ) -> Result<ConsumerArtifactEvidence, ConsumerArtifactPlanError> {
        self.execute_next_with_evidence_error(context, output_dir)
            .map_err(ConsumerArtifactPlanExecutionError::into_legacy)
    }

    /// Executes one stage and sends a clipboard request to the host only for a V2 clipboard stage.
    pub fn execute_next_with_clipboard_port(
        &mut self,
        context: &egui::Context,
        output_dir: &Path,
        port: &mut dyn ConsumerArtifactClipboardPort,
    ) -> Result<ConsumerArtifactEvidence, ConsumerArtifactPlanError> {
        self.execute_next_inner(context, output_dir, Some(port))
            .map_err(ConsumerArtifactPlanExecutionError::into_legacy)
    }

    /// 次のstageを実行し、Unicode証跡の失敗原因を文字列へ変換せずに返す。
    pub fn execute_next_with_evidence_error(
        &mut self,
        context: &egui::Context,
        output_dir: &Path,
    ) -> Result<ConsumerArtifactEvidence, ConsumerArtifactPlanExecutionError> {
        self.execute_next_inner(context, output_dir, None)
    }

    fn execute_next_inner(
        &mut self,
        context: &egui::Context,
        output_dir: &Path,
        mut clipboard_port: Option<&mut dyn ConsumerArtifactClipboardPort>,
    ) -> Result<ConsumerArtifactEvidence, ConsumerArtifactPlanExecutionError> {
        if let Some(stage) = self.failed_stage {
            return Err(ConsumerArtifactPlanError::StageExecutionFailed(stage).into());
        }
        let index = self.next_stage;
        let stage_id = format!("consumer-stage-{index:04}");
        preflight_output(output_dir, &stage_id)?;
        let prepared = self.prepare_stage(index)?;
        self.failed_stage = Some(index);
        let result = (|| {
            let (frame, clipboard_receipt) =
                self.render_prepared_stage(context, &prepared, index, &mut clipboard_port)?;
            forward_stage_events(&frame)?;
            let evidence = self.capture_evidence(
                &frame,
                &prepared,
                &stage_id,
                index,
                clipboard_receipt,
                output_dir,
            )?;
            write_manifest(output_dir, &evidence)?;
            Ok(evidence)
        })();
        match result {
            Ok(evidence) => {
                let () = {
                    self.record_issued_receipt(&evidence);
                    self.next_stage += 1;
                };
                self.prepared_stage = None;
                self.failed_stage = None;
                Ok(evidence)
            }
            Err(error) => {
                cleanup_stage_output(output_dir, &stage_id)?;
                Err(error)
            }
        }
    }

    fn prepare_stage(&mut self, index: usize) -> Result<PreparedStage, ConsumerArtifactPlanError> {
        let binding = self
            .bindings
            .get_mut(index)
            .ok_or(ConsumerArtifactPlanError::PlanComplete)?;
        if index > 0 && self.prepared_stage != Some(index) {
            if let Some(lease) = binding.take_root_lease() {
                self.root
                    .synchronize_with_lease_preserving_state(lease)
                    .map_err(map_root_error)?;
            } else {
                let token = binding
                    .take_token()
                    .ok_or(ConsumerArtifactPlanError::StageAlreadyConsumed(index))?;
                self.root.synchronize(token).map_err(map_root_error)?;
            }
            self.prepared_stage = Some(index);
        }
        Ok(PreparedStage {
            interaction: binding.interaction,
            leaf: binding.leaf.clone(),
            action_target: binding.action_target().to_owned(),
            search_navigation_key: binding.search_navigation_key,
            clipboard_operation: binding.clipboard_operation,
        })
    }

    fn render_prepared_stage(
        &mut self,
        context: &egui::Context,
        prepared: &PreparedStage,
        index: usize,
        clipboard_port: &mut Option<&mut dyn ConsumerArtifactClipboardPort>,
    ) -> Result<
        (
            EguiTextCommandSurfaceHostRootFrame,
            Option<ConsumerArtifactClipboardReceipt>,
        ),
        ConsumerArtifactPlanError,
    > {
        if let Some(operation) = prepared.clipboard_operation {
            let port = clipboard_port
                .as_deref_mut()
                .ok_or(ConsumerArtifactPlanError::ClipboardPortRequired)?;
            let (frame, receipt) = apply_clipboard_stage(
                &mut self.root,
                context,
                prepared.leaf.clone(),
                operation,
                self.root_revision + index as u64,
                self.issuance_nonce.saturating_add(index as u64),
                port,
            )?;
            Ok((frame, Some(receipt)))
        } else {
            render_stage(
                &mut self.root,
                context,
                prepared.interaction,
                prepared.action_target.as_str(),
                prepared.search_navigation_key,
            )
            .map(|frame| (frame, None))
        }
    }

    fn capture_evidence(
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

    pub(super) fn record_issued_receipt(&mut self, evidence: &ConsumerArtifactEvidence) {
        self.issued_receipts.insert(
            evidence.receipt.fingerprint.clone(),
            (
                evidence.receipt.leaf.clone(),
                evidence.receipt.stage_id.clone(),
                evidence.receipt.root_revision,
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::execution_frame::{
        ArtifactStageDispatcher, artifact_stage_dispatch_error, map_forwarding_error,
    };
    use super::*;
    use crate::egui::text_command_surface::{
        EguiTextCommandSurfaceRootEventBatchDispatchError,
        EguiTextCommandSurfaceRootEventBatchForwardError, KucRootEventBatchDispatcher,
    };

    #[test]
    fn artifact_stage_dispatcher_accepts_every_generic_event_class() {
        let mut dispatcher = ArtifactStageDispatcher;
        assert_eq!(dispatcher.dispatch_text_events(Vec::new()), Ok(()));
        assert_eq!(dispatcher.dispatch_toolbar_events(Vec::new()), Ok(()));
        assert_eq!(dispatcher.dispatch_floating_events(Vec::new()), Ok(()));
        assert_eq!(dispatcher.dispatch_search_events(Vec::new()), Ok(()));
        assert_eq!(dispatcher.dispatch_context_menu_events(Vec::new()), Ok(()));
    }

    #[test]
    fn forwarding_error_is_mapped_to_artifact_error() {
        assert!(matches!(
            map_forwarding_error(EguiTextCommandSurfaceRootEventBatchForwardError::AlreadyConsumed),
            ConsumerArtifactPlanError::Artifact(message) if message.contains("AlreadyConsumed")
        ));
    }

    #[test]
    fn artifact_stage_dispatch_error_reports_opaque_host_effect_rejection() {
        assert!(
            artifact_stage_dispatch_error(
                EguiTextCommandSurfaceRootEventBatchDispatchError::OpaqueHostEffect
            )
            .contains("OpaqueHostEffect")
        );
    }
}
