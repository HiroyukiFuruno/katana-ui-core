use super::*;

#[test]
fn issuer_requires_the_complete_ordered_full_editor_sequence() {
    let issuer = ConsumerArtifactPlanIssuer::new();
    let complete = complete_bindings(1, b"complete-sequence-target");
    assert!(
        issuer
            .issue(ConsumerArtifactPlanV1::new(1, complete))
            .is_ok()
    );

    let mut missing = complete_bindings(1, b"complete-sequence-target");
    missing.pop();
    assert!(matches!(
        issuer.issue(ConsumerArtifactPlanV1::new(1, missing)),
        Err(ConsumerArtifactPlanError::IncompleteStageSequence)
    ));

    let mut reordered = complete_bindings(1, b"complete-sequence-target");
    reordered.swap(0, 1);
    assert!(matches!(
        issuer.issue(ConsumerArtifactPlanV1::new(1, reordered)),
        Err(ConsumerArtifactPlanError::IncompleteStageSequence)
    ));

    let mut repeated = complete_bindings(1, b"complete-sequence-target");
    repeated[1].interaction = repeated[0].interaction;
    assert!(matches!(
        issuer.issue(ConsumerArtifactPlanV1::new(1, repeated)),
        Err(ConsumerArtifactPlanError::IncompleteStageSequence)
    ));
}

#[test]
fn issuer_v2_accepts_more_than_ten_generic_stages_without_relaxing_v1() {
    let bindings = (0..11)
        .map(|index| {
            ConsumerArtifactStageBinding::new(
                ConsumerArtifactLeafId::new(format!("variable-stage-{index}")).expect("leaf"),
                GenericInteractionClass::ImeCommit,
                GenericEffectClass::NoHostEffect,
                EguiTextCommandSurfaceHostProjectionEncoder::token(
                    40 + index,
                    b"variable-plan-target",
                    super::super::presentation(),
                    TextCommandSurfaceStyle::standard().expect("standard style"),
                )
                .expect("token"),
            )
        })
        .collect();
    let plan = ConsumerArtifactPlanIssuer::new()
        .issue_v2(ConsumerArtifactPlanV2::new(40, bindings))
        .expect("variable plan");

    assert_eq!(plan.remaining_stage_count(), 11);
}

#[test]
fn issuer_rejects_a_caller_supplied_color_emoji_pin_that_does_not_match_loaded_bytes() {
    let mut options = KucUnicodeColorGlyphEvidenceOptions::default();
    let Some(candidate) = options
        .config
        .emoji_candidates
        .iter()
        .find(|path| path.is_file())
        .cloned()
    else {
        return;
    };
    options.config.emoji_candidates = vec![candidate];
    options.config.emoji_candidate_sha256 = vec![crate::text_raster::PlatformFontSha256::digest(
        b"substituted color emoji font",
    )];
    let mut plan = ConsumerArtifactPlanIssuer::with_unicode_evidence_options(options)
        .issue(ConsumerArtifactPlanV1::new(
            1,
            complete_bindings(1, b"consumer-target"),
        ))
        .expect("plan should issue");

    let error = match plan.execute_next(
        &egui::Context::default(),
        temp_dir("mismatched-caller-pin").as_path(),
    ) {
        Ok(_) => panic!("a mismatched caller pin must not produce evidence"),
        Err(error) => error,
    };
    assert!(
        matches!(error, ConsumerArtifactPlanError::UnicodeEvidence(_)),
        "{error}"
    );
    assert_eq!(plan.remaining_stage_count(), 10);
}

#[test]
fn artifact_unicode_options_use_a_kuc_owned_readable_emoji_pin() {
    let default_options = KucUnicodeColorGlyphEvidenceOptions::default();
    let options = artifact_unicode_evidence_options();
    let has_matching_declared_pin = default_options
        .config
        .emoji_candidates
        .iter()
        .zip(&default_options.config.emoji_candidate_sha256)
        .any(|(path, expected)| {
            std::fs::read(path).ok().is_some_and(|bytes| {
                crate::text_raster::PlatformFontSha256::digest(&bytes) == *expected
            })
        });
    if has_matching_declared_pin {
        assert_eq!(
            options.config.emoji_candidates,
            default_options.config.emoji_candidates
        );
        assert_eq!(
            options.config.emoji_candidate_sha256,
            default_options.config.emoji_candidate_sha256
        );
        return;
    }

    let Some((candidate, hash)) = default_options
        .config
        .emoji_candidates
        .iter()
        .find_map(|path| {
            std::fs::read(path).ok().map(|bytes| {
                (
                    path.clone(),
                    crate::text_raster::PlatformFontSha256::digest(&bytes),
                )
            })
        })
    else {
        assert!(options.config.emoji_candidate_sha256.is_empty());
        return;
    };
    assert_eq!(options.config.emoji_candidates, vec![candidate]);
    assert_eq!(options.config.emoji_candidate_sha256, vec![hash]);
}
