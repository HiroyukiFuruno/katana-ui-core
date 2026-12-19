use super::*;

#[cfg(target_os = "linux")]
pub(super) fn clipboard_bindings() -> Vec<ConsumerArtifactStageBinding> {
    let session = FullTextCommandSurfaceScenarioSession::new_consumer_artifact();
    let leases = [
        session.retain_lease().expect("initial clipboard lease"),
        session.synchronize_lease().expect("cut clipboard lease"),
        session.synchronize_lease().expect("paste clipboard lease"),
    ];
    [
        ConsumerArtifactClipboardOperation::Copy,
        ConsumerArtifactClipboardOperation::Cut,
        ConsumerArtifactClipboardOperation::Paste,
    ]
    .into_iter()
    .zip(leases)
    .enumerate()
    .map(|(index, (operation, lease))| {
        ConsumerArtifactStageBinding::clipboard_from_host_projection_lease(
            ConsumerArtifactLeafId::new(format!("clipboard-stage-{index}")).expect("leaf"),
            operation,
            GenericEffectClass::NoHostEffect,
            lease,
        )
    })
    .collect()
}

#[cfg(target_os = "linux")]
impl ConsumerArtifactClipboardPort for ClipboardFixture {
    fn deliver(
        &mut self,
        request: ConsumerArtifactClipboardRequest,
    ) -> Result<ConsumerArtifactClipboardResponse, ConsumerArtifactClipboardPortError> {
        self.delivered.push(request.operation());
        match request.operation() {
            ConsumerArtifactClipboardOperation::Copy | ConsumerArtifactClipboardOperation::Cut => {
                self.writes += 1;
                Ok(ConsumerArtifactClipboardResponse::acknowledged(&request))
            }
            ConsumerArtifactClipboardOperation::Paste => Ok(
                ConsumerArtifactClipboardResponse::paste(&request, "host-owned paste"),
            ),
        }
    }
}

#[test]
#[cfg(target_os = "linux")]
fn clipboard_stages_execute_real_raw_input_and_publish_one_shot_receipts() {
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue_v2(ConsumerArtifactPlanV2::new(1, clipboard_bindings()))
        .expect("clipboard plan");
    let context = egui::Context::default();
    let output_dir = temp_dir("clipboard-stages");
    let mut host = ClipboardFixture::default();

    let copy = plan
        .execute_next_with_clipboard_port(&context, &output_dir, &mut host)
        .expect("copy stage");
    let cut = plan
        .execute_next_with_clipboard_port(&context, &output_dir, &mut host)
        .expect("cut stage");
    let paste = plan
        .execute_next_with_clipboard_port(&context, &output_dir, &mut host)
        .expect("paste stage");

    assert!(copy.clipboard_receipt().is_some_and(|receipt| {
        receipt.operation() == ConsumerArtifactClipboardOperation::Copy
            && !receipt.document_changed()
    }));
    assert!(cut.clipboard_receipt().is_some_and(|receipt| {
        receipt.operation() == ConsumerArtifactClipboardOperation::Cut && receipt.document_changed()
    }));
    assert!(paste.clipboard_receipt().is_some_and(|receipt| {
        receipt.operation() == ConsumerArtifactClipboardOperation::Paste
            && receipt.document_changed()
    }));
    assert_eq!(
        host.delivered,
        vec![
            ConsumerArtifactClipboardOperation::Copy,
            ConsumerArtifactClipboardOperation::Cut,
            ConsumerArtifactClipboardOperation::Paste,
        ]
    );
    assert_eq!(host.writes, 2);
    assert_eq!(plan.remaining_stage_count(), 0);

    let receipt = copy.into_forwarding_receipt();
    assert_eq!(plan.consume_forwarding_receipt_once(receipt), Ok(()));
}

#[cfg(target_os = "linux")]
impl ConsumerArtifactClipboardPort for StaleClipboardFixture {
    fn deliver(
        &mut self,
        request: ConsumerArtifactClipboardRequest,
    ) -> Result<ConsumerArtifactClipboardResponse, ConsumerArtifactClipboardPortError> {
        if let Some(first) = &self.first {
            return Ok(ConsumerArtifactClipboardResponse::acknowledged(first));
        }
        self.first = Some(request.clone());
        Ok(ConsumerArtifactClipboardResponse::acknowledged(&request))
    }
}

#[cfg(target_os = "linux")]
impl ConsumerArtifactClipboardPort for RejectingClipboardFixture {
    fn deliver(
        &mut self,
        request: ConsumerArtifactClipboardRequest,
    ) -> Result<ConsumerArtifactClipboardResponse, ConsumerArtifactClipboardPortError> {
        assert_eq!(
            request.operation(),
            ConsumerArtifactClipboardOperation::Copy
        );
        assert!(request.selection_end() >= request.selection_start());
        assert_eq!(request.root_revision(), 1);
        assert_eq!(request.leaf().as_str(), "clipboard-stage-0");
        Err(ConsumerArtifactClipboardPortError::rejected(
            "host policy rejected clipboard copy",
        ))
    }
}

#[test]
#[cfg(target_os = "linux")]
fn clipboard_stage_surfaces_a_typed_host_rejection_without_mutating_the_plan() {
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue_v2(ConsumerArtifactPlanV2::new(
            1,
            clipboard_bindings().into_iter().take(1).collect(),
        ))
        .expect("clipboard plan");
    let context = egui::Context::default();
    let output_dir = temp_dir("clipboard-port-rejection");
    let mut host = RejectingClipboardFixture;

    assert!(matches!(
        plan.execute_next_with_clipboard_port(&context, &output_dir, &mut host),
        Err(ConsumerArtifactPlanError::ClipboardPort(message))
            if message == "host policy rejected clipboard copy"
    ));
    assert_eq!(plan.remaining_stage_count(), 1);
}

#[test]
fn interaction_errors_are_mapped_to_artifact_plan_errors() {
    assert_eq!(
        interaction_error("semantic action was rejected"),
        ConsumerArtifactPlanError::Artifact(
            "KUC interaction protocol failed: semantic action was rejected".to_owned()
        )
    );
}
