use super::*;

#[test]
#[cfg(target_os = "linux")]
fn semantic_interaction_stages_use_the_retained_root_locator() {
    let context = egui::Context::default();
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue(ConsumerArtifactPlanV1::new(
            1,
            complete_semantic_bindings(1, b"semantic-target"),
        ))
        .expect("semantic plan");
    let output_dir = temp_dir("semantic-sequence");
    for _ in GenericInteractionClass::FULL_EDITOR_SEQUENCE {
        plan.execute_next(&context, &output_dir)
            .expect("semantic stage follows the KUC-issued locator protocol");
    }
    assert_eq!(plan.remaining_stage_count(), 0);
    assert!(matches!(
        plan.execute_next(&context, &output_dir),
        Err(ConsumerArtifactPlanError::PlanComplete)
    ));
}

#[test]
fn issuer_rejects_invalid_schema_empty_duplicate_and_overflow_plans() {
    let issuer = ConsumerArtifactPlanIssuer::new();
    assert!(matches!(
        issuer.issue(ConsumerArtifactPlanV1::with_schema_version(
            2,
            1,
            Vec::new()
        )),
        Err(ConsumerArtifactPlanError::UnsupportedSchemaVersion(2))
    ));
    assert!(matches!(
        issuer.issue(ConsumerArtifactPlanV1::new(1, Vec::new())),
        Err(ConsumerArtifactPlanError::EmptyPlan)
    ));
    assert!(matches!(
        issuer.issue(ConsumerArtifactPlanV1::new(
            1,
            vec![binding("leaf", 1), binding("leaf", 2)],
        )),
        Err(ConsumerArtifactPlanError::DuplicateLeaf(value)) if value == "leaf"
    ));
    assert!(matches!(
        issuer.issue(ConsumerArtifactPlanV1::new(
            u64::MAX,
            GenericInteractionClass::FULL_EDITOR_SEQUENCE
                .into_iter()
                .enumerate()
                .map(|(index, interaction)| {
                    ConsumerArtifactStageBinding::new(
                        ConsumerArtifactLeafId::new(format!("overflow-{index}")).expect("leaf"),
                        interaction,
                        GenericEffectClass::NoHostEffect,
                        token(if index == 0 { u64::MAX } else { 0 }),
                    )
                })
                .collect(),
        )),
        Err(ConsumerArtifactPlanError::RevisionOverflow)
    ));
}

#[test]
fn issuer_v2_rejects_an_unsupported_schema_before_emitting_media() {
    assert!(matches!(
        ConsumerArtifactPlanIssuer::new().issue_v2(ConsumerArtifactPlanV2::with_schema_version(
            1,
            1,
            vec![binding("variable-stage", 1)],
        )),
        Err(ConsumerArtifactPlanError::UnsupportedSchemaVersion(1))
    ));
}

#[test]
fn text_interaction_requires_a_record_change() {
    assert_eq!(ensure_record_changed("before", "after"), Ok(()));
    assert!(matches!(
        ensure_record_changed("same", "same"),
        Err(ConsumerArtifactPlanError::Artifact(message)) if message == "KUC interaction protocol failed: text interaction did not change the retained text target"
    ));
}

#[test]
fn scroll_interaction_requires_a_retained_viewport_offset_change() {
    assert_eq!(ensure_scroll_changed(0, 24), Ok(()));
    assert!(matches!(
        ensure_scroll_changed(0, 0),
        Err(ConsumerArtifactPlanError::Artifact(message)) if message == "KUC interaction protocol failed: scroll interaction did not move the retained viewport"
    ));
}

#[test]
fn issuer_rejects_stale_or_consumed_stages_before_root_retention() {
    let mut stale = complete_bindings(4, b"stale-target");
    stale[0] = binding_from_encoder_with_interaction(
        "leaf",
        3,
        b"stale-target",
        GenericInteractionClass::TextInput,
    );
    assert!(matches!(
        ConsumerArtifactPlanIssuer::new().issue(ConsumerArtifactPlanV1::new(4, stale)),
        Err(ConsumerArtifactPlanError::StaleRevision {
            stage: 0,
            expected: 4,
            actual: 3,
        })
    ));
    let mut plan = ConsumerArtifactPlanV1::new(1, complete_bindings(1, b"consumed-target"));
    plan.bindings[1].token = None;
    assert!(matches!(
        ConsumerArtifactPlanIssuer::new().issue(plan),
        Err(ConsumerArtifactPlanError::StageAlreadyConsumed(1))
    ));
}

#[test]
#[cfg(target_os = "linux")]
fn execute_next_rejects_existing_output_and_issuer_rejects_changed_root_identity() {
    let mut collision_plan = ConsumerArtifactPlanIssuer::new()
        .issue(ConsumerArtifactPlanV1::new(
            11,
            complete_bindings(11, b"consumer-target-collision"),
        ))
        .expect("plan should issue");
    let context = egui::Context::default();
    let collision_dir = temp_dir("preflight");
    let existing = collision_dir.join("consumer-stage-0000.png");
    std::fs::write(&existing, b"occupied").expect("write marker");
    match collision_plan.execute_next(&context, collision_dir.as_path()) {
        Err(ConsumerArtifactPlanError::ExistingMedia(path)) => assert_eq!(path, existing),
        Err(other) => panic!("expected output collision, got {other}"),
        Ok(_) => panic!("existing output must reject execution"),
    }

    let mut changed_root = complete_bindings(1, b"same-target");
    changed_root[1] = binding_from_encoder("leaf-sync-2", 2, b"changed-target");
    assert!(matches!(
        ConsumerArtifactPlanIssuer::new().issue(ConsumerArtifactPlanV1::new(1, changed_root)),
        Err(ConsumerArtifactPlanError::TokenRootMismatch)
    ));
}

#[test]
fn unicode_evidence_fails_closed_without_a_pinned_face() {
    let mut options = KucUnicodeColorGlyphEvidenceOptions::default();
    options.config.emoji_candidate_sha256.clear();
    assert!(matches!(
        capture_unicode_evidence_typed(options)
            .map_err(ConsumerArtifactPlanExecutionError::into_legacy),
        Err(ConsumerArtifactPlanError::UnicodeEvidence(_))
    ));
}
