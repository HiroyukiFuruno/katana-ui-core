use super::*;

pub(in super::super) fn issue_stage_count(
    token: EguiTextCommandSurfacePresentationToken,
) -> Result<usize, ConsumerArtifactPlanError> {
    let plan = ConsumerArtifactPlanV1::new(
        1,
        vec![ConsumerArtifactStageBinding::new(
            ConsumerArtifactLeafId::new("source-derived-leaf")?,
            GenericInteractionClass::ImeCommit,
            GenericEffectClass::OpaqueForwarding,
            token,
        )],
    );
    ConsumerArtifactPlanIssuer::new()
        .issue(plan)
        .map(|issued| issued.remaining_stage_count())
}

pub(in super::super) fn issue_clipboard_stage(
    token: EguiTextCommandSurfacePresentationToken,
) -> Result<usize, ConsumerArtifactPlanError> {
    ConsumerArtifactPlanIssuer::new()
        .issue_v2(ConsumerArtifactPlanV2::new(
            1,
            vec![ConsumerArtifactStageBinding::clipboard(
                ConsumerArtifactLeafId::new("foreign-clipboard-stage")?,
                ConsumerArtifactClipboardOperation::Copy,
                GenericEffectClass::NoHostEffect,
                token,
            )],
        ))
        .map(|issued| issued.remaining_stage_count())
}

impl ConsumerArtifactClipboardPort for HostClipboard {
    fn deliver(
        &mut self,
        request: ConsumerArtifactClipboardRequest,
    ) -> Result<ConsumerArtifactClipboardResponse, ConsumerArtifactClipboardPortError> {
        self.operations.push(request.operation());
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

pub(super) fn assert_clipboard_receipt(
    evidence: &katana_ui_core::egui::text_command_surface::ConsumerArtifactEvidence,
    operation: ConsumerArtifactClipboardOperation,
    document_changed: bool,
) {
    assert!(evidence.clipboard_receipt().is_some_and(|receipt| {
        receipt.operation() == operation && receipt.document_changed() == document_changed
    }));
}

pub(super) fn assert_clipboard_manifests(
    output: &std::path::Path,
) -> Result<(), serde_json::Error> {
    for (stage, operation, changed) in [
        ("consumer-stage-0000", "copy", false),
        ("consumer-stage-0001", "cut", true),
        ("consumer-stage-0002", "paste", true),
    ] {
        let bytes = std::fs::read(output.join(format!("{stage}.consumer-artifact.json")))
            .expect("clipboard artifact manifest");
        let manifest: serde_json::Value = serde_json::from_slice(&bytes)?;
        assert_eq!(manifest["clipboard_operation"], operation);
        assert_eq!(manifest["clipboard_document_changed"], changed);
        assert!(!manifest.to_string().contains("host-owned paste"));
    }
    Ok(())
}

pub(in super::super) fn execute_clipboard_stages() -> Result<(), Box<dyn std::error::Error>> {
    let operations = [
        ConsumerArtifactClipboardOperation::Copy,
        ConsumerArtifactClipboardOperation::Cut,
        ConsumerArtifactClipboardOperation::Paste,
    ];
    let session = FullTextCommandSurfaceScenarioSession::new_consumer_artifact();
    let leases = [
        session.retain_lease()?,
        session.synchronize_lease()?,
        session.synchronize_lease()?,
    ];
    let bindings = operations
        .into_iter()
        .zip(leases)
        .enumerate()
        .map(|(index, (operation, lease))| {
            Ok(
                ConsumerArtifactStageBinding::clipboard_from_host_projection_lease(
                    ConsumerArtifactLeafId::new(format!("foreign-clipboard-{index}"))?,
                    operation,
                    GenericEffectClass::NoHostEffect,
                    lease,
                ),
            )
        })
        .collect::<Result<Vec<_>, ConsumerArtifactPlanError>>()?;
    let mut plan =
        ConsumerArtifactPlanIssuer::new().issue_v2(ConsumerArtifactPlanV2::new(1, bindings))?;
    let context = egui::Context::default();
    let output = tempfile::tempdir()?;
    let mut host = HostClipboard::default();
    let copy = plan.execute_next_with_clipboard_port(&context, output.path(), &mut host)?;
    let cut = plan.execute_next_with_clipboard_port(&context, output.path(), &mut host)?;
    let paste = plan.execute_next_with_clipboard_port(&context, output.path(), &mut host)?;

    assert_clipboard_receipt(&copy, ConsumerArtifactClipboardOperation::Copy, false);
    assert_clipboard_receipt(&cut, ConsumerArtifactClipboardOperation::Cut, true);
    assert_clipboard_receipt(&paste, ConsumerArtifactClipboardOperation::Paste, true);
    assert_eq!(host.operations, operations);
    assert_eq!(host.writes, 2);
    assert_eq!(plan.remaining_stage_count(), 0);
    assert_clipboard_manifests(output.path())?;
    Ok(())
}

pub(in super::super) fn execute_search_artifact_stages(
    leaves: &[&str],
    keys: &[ConsumerArtifactSearchNavigationKey],
) -> Result<(), Box<dyn std::error::Error>> {
    let bindings = search_bindings(leaves, keys)?;
    let mut plan =
        ConsumerArtifactPlanIssuer::new().issue_v2(ConsumerArtifactPlanV2::new(1, bindings))?;
    let output = tempfile::tempdir()?;
    let context = egui::Context::default();
    for (index, leaf) in leaves.iter().enumerate() {
        let evidence = plan.execute_next(&context, output.path())?;
        assert_eq!(evidence.leaf().as_str(), *leaf);
        assert_eq!(evidence.root_revision(), index as u64 + 1);
        assert_eq!(evidence.accesskit_snapshot_hash().len(), 64);
        assert_eq!(evidence.unicode_evidence_hash().len(), 64);
        assert!(
            output
                .path()
                .join(format!("consumer-stage-{index:04}.png"))
                .is_file()
        );
        let receipt = evidence.into_forwarding_receipt();
        assert_eq!(plan.consume_forwarding_receipt_once(receipt), Ok(()));
    }
    assert_eq!(plan.remaining_stage_count(), 0);
    Ok(())
}
