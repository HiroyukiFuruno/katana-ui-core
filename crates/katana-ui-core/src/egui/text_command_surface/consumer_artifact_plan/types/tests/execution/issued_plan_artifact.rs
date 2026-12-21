use super::*;

#[test]
#[cfg(target_os = "linux")]
fn issued_plan_executes_stages_and_collects_expected_artifact_evidence() {
    let mut bindings = complete_bindings(7, b"consumer-target");
    bindings[0].leaf = ConsumerArtifactLeafId::new("leaf-a").expect("leaf");
    bindings[1].leaf = ConsumerArtifactLeafId::new("leaf-b").expect("leaf");
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue(ConsumerArtifactPlanV1::new(7, bindings))
        .expect("plan should issue");
    assert_eq!(plan.remaining_stage_count(), 10);

    let context = egui::Context::default();
    let output_dir = temp_dir("execute-success");
    let first = plan
        .execute_next(&context, output_dir.as_path())
        .expect("first stage should execute with the pinned Linux color emoji");
    assert_stage_evidence(
        &first,
        output_dir.as_path(),
        "consumer-stage-0000",
        "leaf-a",
        7,
    );
    assert_eq!(plan.issued_receipts.len(), 1);
    plan.record_issued_receipt(&first);
    assert_eq!(plan.issued_receipts.len(), 1);
    let manifest: serde_json::Value = serde_json::from_slice(
        &std::fs::read(output_dir.join("consumer-stage-0000.consumer-artifact.json"))
            .expect("manifest should read"),
    )
    .expect("manifest should parse");
    assert_eq!(
        manifest["stage_id"],
        serde_json::json!("consumer-stage-0000")
    );
    assert_eq!(plan.remaining_stage_count(), 9);

    let second = plan
        .execute_next(&context, output_dir.as_path())
        .expect("second stage should execute");
    assert_stage_evidence(
        &second,
        output_dir.as_path(),
        "consumer-stage-0001",
        "leaf-b",
        8,
    );
    assert_eq!(plan.issued_receipts.len(), 2);
    assert_eq!(plan.remaining_stage_count(), 8);
    assert_eq!(
        plan.consume_forwarding_receipt_once(second.into_forwarding_receipt()),
        Ok(())
    );
}

#[test]
#[cfg(target_os = "linux")]
fn artifact_stage_forwarder_dispatches_a_closed_root_frame() {
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue(ConsumerArtifactPlanV1::new(
            1,
            complete_bindings(1, b"forwarder-target"),
        ))
        .expect("plan should issue");
    let frame = show_frame(
        &mut plan.root,
        &egui::Context::default(),
        egui::RawInput::default(),
    )
    .expect("root frame");
    forward_stage_events(&frame)
        .expect("closed root frame forwards through the artifact dispatcher");
}

#[test]
#[cfg(target_os = "linux")]
fn forwarding_receipts_reject_a_different_issued_plan() {
    let context = egui::Context::default();
    let mut first_plan = ConsumerArtifactPlanIssuer::new()
        .issue(ConsumerArtifactPlanV1::new(
            1,
            complete_bindings(1, b"shared-receipt-root"),
        ))
        .expect("first plan");
    let mut second_plan = ConsumerArtifactPlanIssuer::new()
        .issue(ConsumerArtifactPlanV1::new(
            1,
            complete_bindings(1, b"shared-receipt-root"),
        ))
        .expect("second plan");
    let first = first_plan
        .execute_next(&context, temp_dir("first-receipt-root").as_path())
        .expect("first evidence");
    second_plan
        .execute_next(&context, temp_dir("second-receipt-root").as_path())
        .expect("second evidence");

    assert!(matches!(
        second_plan.consume_forwarding_receipt_once(first.into_forwarding_receipt()),
        Err(ConsumerArtifactPlanError::ReceiptCrossBind)
    ));
}

#[test]
fn issued_plan_records_a_successful_receipt_without_a_platform_raster() {
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue(ConsumerArtifactPlanV1::new(
            1,
            complete_bindings(1, b"receipt-target"),
        ))
        .expect("plan");
    let leaf = ConsumerArtifactLeafId::new("receipt-leaf").expect("leaf");
    let evidence = ConsumerArtifactEvidence {
        diagnostics_scope_identity: None,
        stage_id: String::from("consumer-stage-0000"),
        leaf: leaf.clone(),
        root_revision: 1,
        png_sha256: String::from("png"),
        pixel_hash: String::from("pixels"),
        root_record_hash: String::from("record"),
        accesskit_snapshot_hash: String::from("accesskit"),
        unicode_evidence_hash: String::from("unicode"),
        unicode_evidence_json: Vec::new(),
        clipboard_receipt: None,
        receipt: ConsumerArtifactForwardingReceipt {
            leaf,
            stage_id: String::from("consumer-stage-0000"),
            root_revision: 1,
            root_identity_fingerprint: String::from("root"),
            consumed: false,
            fingerprint: String::from("receipt"),
        },
    };

    plan.record_issued_receipt(&evidence);
    assert_eq!(plan.issued_receipts.len(), 1);
}

#[test]
fn issuer_fails_closed_for_opaque_forwarding_without_a_transport_forwarder() {
    let opaque_binding = ConsumerArtifactStageBinding::new(
        ConsumerArtifactLeafId::new("opaque-forwarding").expect("leaf"),
        GenericInteractionClass::ToolbarActivation,
        GenericEffectClass::OpaqueForwarding,
        token(1),
    );

    assert!(matches!(
        ConsumerArtifactPlanIssuer::new()
            .issue(ConsumerArtifactPlanV1::new(1, vec![opaque_binding],)),
        Err(ConsumerArtifactPlanError::UnsupportedEffectClass(
            GenericEffectClass::OpaqueForwarding
        ))
    ));
}
