use super::*;

pub(super) fn consecutive_search_lease_bindings() -> Vec<ConsumerArtifactStageBinding> {
    let session = FullTextCommandSurfaceScenarioSession::new_consumer_artifact();
    [
        session.retain_lease().expect("initial search lease"),
        session.synchronize_lease().expect("next search lease"),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, lease)| {
        ConsumerArtifactStageBinding::from_host_projection_lease(
            ConsumerArtifactLeafId::new(format!("search-lease-{index}")).expect("leaf"),
            "search",
            GenericInteractionClass::Search,
            GenericEffectClass::NoHostEffect,
            lease,
        )
    })
    .collect()
}

#[test]
fn issuer_v2_accepts_preissued_consecutive_search_leases() {
    let plan = ConsumerArtifactPlanIssuer::new()
        .issue_v2(ConsumerArtifactPlanV2::new(
            1,
            consecutive_search_lease_bindings(),
        ))
        .expect("consecutive search lease plan");

    assert_eq!(plan.remaining_stage_count(), 2);
}

#[test]
fn issuer_rejects_search_navigation_on_a_non_search_stage() {
    let binding =
        binding("not-search", 1).search_navigation_key(ConsumerArtifactSearchNavigationKey::Enter);
    assert!(matches!(
        ConsumerArtifactPlanIssuer::new().issue_v2(ConsumerArtifactPlanV2::new(1, vec![binding])),
        Err(ConsumerArtifactPlanError::SearchNavigationRequiresSearchStage)
    ));
}

#[test]
fn issuer_rejects_a_clipboard_class_without_its_typed_operation_binding() {
    let binding = binding_from_encoder_with_interaction(
        "missing-clipboard-operation",
        1,
        b"clipboard-target".to_vec(),
        GenericInteractionClass::Clipboard,
    );
    assert!(matches!(
        ConsumerArtifactPlanIssuer::new().issue_v2(ConsumerArtifactPlanV2::new(1, vec![binding])),
        Err(ConsumerArtifactPlanError::UnsupportedClipboardBinding)
    ));
}

#[test]
#[cfg(target_os = "linux")]
fn clipboard_stage_rejects_a_stale_or_reused_host_response() {
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue_v2(ConsumerArtifactPlanV2::new(
            1,
            clipboard_bindings().into_iter().take(2).collect(),
        ))
        .expect("clipboard plan");
    let context = egui::Context::default();
    let output_dir = temp_dir("clipboard-stale-response");
    let mut host = StaleClipboardFixture::default();

    plan.execute_next_with_clipboard_port(&context, &output_dir, &mut host)
        .expect("first response is current");
    assert!(matches!(
        plan.execute_next_with_clipboard_port(&context, &output_dir, &mut host),
        Err(ConsumerArtifactPlanError::StaleClipboardResponse)
    ));
}

#[cfg(target_os = "linux")]
pub(super) fn assert_stage_evidence(
    evidence: &ConsumerArtifactEvidence,
    output_dir: &std::path::Path,
    stage_id: &str,
    leaf: &str,
    revision: u64,
) {
    assert_eq!(evidence.stage_id(), stage_id);
    assert_eq!(evidence.root_revision(), revision);
    assert_eq!(evidence.leaf().as_str(), leaf);
    assert_eq!(evidence.png_sha256().len(), SHA256_HEX_LENGTH);
    assert_eq!(evidence.pixel_hash().len(), SHA256_HEX_LENGTH);
    assert_eq!(evidence.root_record_hash().len(), SHA256_HEX_LENGTH);
    assert_eq!(evidence.accesskit_snapshot_hash().len(), SHA256_HEX_LENGTH);
    assert_eq!(evidence.unicode_evidence_hash().len(), SHA256_HEX_LENGTH);
    let unicode_evidence: serde_json::Value =
        serde_json::from_slice(evidence.unicode_evidence_json()).expect("Unicode evidence JSON");
    assert!(unicode_evidence["catalog_face"]["source_file_path"].is_null());
    assert!(output_dir.join(format!("{stage_id}.png")).is_file());
    assert!(
        output_dir
            .join(format!("{stage_id}.consumer-artifact.json"))
            .is_file()
    );
    assert!(
        output_dir
            .join(format!("{stage_id}.unicode-evidence.json"))
            .is_file()
    );
}

#[test]
#[cfg(target_os = "linux")]
fn v2_plan_reopens_search_for_a_second_preissued_lease() {
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue_v2(ConsumerArtifactPlanV2::new(
            1,
            consecutive_search_lease_bindings(),
        ))
        .expect("consecutive search lease plan");
    let context = egui::Context::default();
    let output_dir = temp_dir("consecutive-search-leases");

    let first = plan
        .execute_next(&context, output_dir.as_path())
        .expect("first search stage");
    assert_stage_evidence(
        &first,
        output_dir.as_path(),
        "consumer-stage-0000",
        "search-lease-0",
        1,
    );
    assert_eq!(
        plan.consume_forwarding_receipt_once(first.into_forwarding_receipt()),
        Ok(())
    );

    let second = plan
        .execute_next(&context, output_dir.as_path())
        .expect("second search stage reopens the retained search strip");
    assert_stage_evidence(
        &second,
        output_dir.as_path(),
        "consumer-stage-0001",
        "search-lease-1",
        2,
    );
    assert_eq!(
        plan.consume_forwarding_receipt_once(second.into_forwarding_receipt()),
        Ok(())
    );
    assert_eq!(plan.remaining_stage_count(), 0);
}
