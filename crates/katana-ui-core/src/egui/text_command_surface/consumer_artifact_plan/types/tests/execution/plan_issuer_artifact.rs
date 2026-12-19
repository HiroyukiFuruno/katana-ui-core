use super::*;

#[test]
#[cfg(target_os = "linux")]
fn semantic_plan_fails_closed_when_a_bound_action_is_unavailable() {
    let mut bindings = complete_semantic_bindings(1, b"unavailable-action-target");
    let binding = &mut bindings[4];
    let replacement = ConsumerArtifactStageBinding::new_with_action_target(
        binding.leaf.clone(),
        "kuc.consumer-artifact.missing-action",
        binding.interaction,
        binding.effect,
        binding.token.take().expect("toolbar token"),
    );
    bindings[4] = replacement;
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue(ConsumerArtifactPlanV1::new(1, bindings))
        .expect("plan should issue before any frame is rendered");
    let context = egui::Context::default();
    let output_dir = temp_dir("unavailable-bound-action");
    for _ in 0..4 {
        plan.execute_next(&context, &output_dir)
            .expect("preceding KUC stages should execute");
    }
    assert!(matches!(
        plan.execute_next(&context, &output_dir),
        Err(ConsumerArtifactPlanError::Artifact(_))
    ));
    assert!(matches!(
        plan.execute_next(&context, &output_dir),
        Err(ConsumerArtifactPlanError::StageExecutionFailed(4))
    ));
}

#[test]
fn issuer_default_and_defensive_effect_display_remain_explicit() {
    assert!(matches!(
        ConsumerArtifactPlanIssuer::default().issue(ConsumerArtifactPlanV1::new(1, Vec::new())),
        Err(ConsumerArtifactPlanError::EmptyPlan)
    ));
    assert!(matches!(
        ConsumerArtifactPlanIssuer::new()
            .clone()
            .issue(ConsumerArtifactPlanV1::new(1, Vec::new())),
        Err(ConsumerArtifactPlanError::EmptyPlan)
    ));
    assert_eq!(
        ConsumerArtifactPlanError::UnsupportedEffectClass(GenericEffectClass::NoHostEffect)
            .to_string(),
        "consumer artifact effect class is unsupported"
    );
}

#[test]
fn root_errors_are_mapped_to_artifact_plan_errors() {
    for error in [
        EguiTextCommandSurfaceRootFactoryError::IdentityChanged,
        EguiTextCommandSurfaceRootFactoryError::StaleRevision {
            current: 4,
            received: 3,
        },
        EguiTextCommandSurfaceRootFactoryError::RevisionConflict { revision: 1 },
    ] {
        assert_eq!(
            map_root_error(error),
            ConsumerArtifactPlanError::TokenRootMismatch
        );
    }
    assert!(matches!(
        map_root_error(EguiTextCommandSurfaceRootFactoryError::Root("kuc root".to_string())),
        ConsumerArtifactPlanError::Root(reason) if reason == "kuc root"
    ));
}

#[test]
#[cfg(target_os = "linux")]
fn execute_next_maps_artifact_write_failure() {
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue(ConsumerArtifactPlanV1::new(
            1,
            complete_bindings(1, b"consumer-target"),
        ))
        .expect("plan should issue");
    let context = egui::Context::default();
    let output_file = temp_dir("write-failure").join("not-a-directory");
    std::fs::write(&output_file, b"file").expect("write output file");
    assert!(matches!(
        plan.execute_next(&context, output_file.as_path()),
        Err(ConsumerArtifactPlanError::Artifact(_))
    ));
    assert!(matches!(
        plan.execute_next(&context, output_file.as_path()),
        Err(ConsumerArtifactPlanError::StageExecutionFailed(0))
    ));
    assert_eq!(plan.remaining_stage_count(), 10);
}

#[test]
fn execute_next_requires_a_trusted_platform_color_emoji_pin() {
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue(ConsumerArtifactPlanV1::new(
            1,
            complete_bindings(1, b"non-linux-target"),
        ))
        .expect("plan should issue");
    let context = egui::Context::default();
    let output_dir = temp_dir("unpinned-color-emoji");
    let has_trusted_pin = !artifact_unicode_evidence_options()
        .config
        .emoji_candidate_sha256
        .is_empty();
    let result = plan.execute_next(&context, output_dir.as_path());
    if has_trusted_pin {
        result.expect("a trusted platform pin must allow Unicode evidence capture");
        assert_eq!(plan.remaining_stage_count(), 9);
    } else {
        assert!(matches!(
            result,
            Err(ConsumerArtifactPlanError::UnicodeEvidence(_))
        ));
        assert_eq!(plan.remaining_stage_count(), 10);
    }
}

#[test]
fn issuer_uses_a_caller_supplied_color_emoji_pin() {
    let mut options = KucUnicodeColorGlyphEvidenceOptions::default();
    let Some((candidate, hash)) = options.config.emoji_candidates.iter().find_map(|path| {
        std::fs::read(path).ok().map(|bytes| {
            (
                path.clone(),
                crate::text_raster::PlatformFontSha256::digest(&bytes),
            )
        })
    }) else {
        return;
    };
    options.config.emoji_candidates = vec![candidate];
    options.config.emoji_candidate_sha256 = vec![hash];
    let mut plan = ConsumerArtifactPlanIssuer::with_unicode_evidence_options(options)
        .issue(ConsumerArtifactPlanV1::new(
            1,
            complete_bindings(1, b"consumer-target"),
        ))
        .expect("plan should issue");

    let result = plan.execute_next(
        &egui::Context::default(),
        temp_dir("caller-supplied-pin").as_path(),
    );
    assert!(
        result.is_ok(),
        "a caller-supplied pin for a readable platform emoji font must be accepted"
    );
}
