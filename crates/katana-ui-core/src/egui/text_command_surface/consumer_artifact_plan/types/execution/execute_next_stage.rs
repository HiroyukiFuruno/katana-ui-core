use super::{
    ConsumerArtifactClipboardPort, ConsumerArtifactClipboardReceipt, ConsumerArtifactEvidence,
    ConsumerArtifactPlanError, ConsumerArtifactPlanExecutionError,
    EguiTextCommandSurfaceHostRootFrame, IssuedConsumerArtifactPlan, Path, PreparedStage,
    apply_clipboard_stage, cleanup_stage_output, forward_stage_events, map_root_error,
    preflight_output, render_stage, write_manifest,
};

impl IssuedConsumerArtifactPlan {
    #[must_use]
    pub fn remaining_stage_count(&self) -> usize {
        self.bindings.len().saturating_sub(self.next_stage)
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

    pub(super) fn execute_next_inner(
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

    pub(super) fn prepare_stage(
        &mut self,
        index: usize,
    ) -> Result<PreparedStage, ConsumerArtifactPlanError> {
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

    pub(super) fn render_prepared_stage(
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

    pub(in super::super) fn record_issued_receipt(&mut self, evidence: &ConsumerArtifactEvidence) {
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
