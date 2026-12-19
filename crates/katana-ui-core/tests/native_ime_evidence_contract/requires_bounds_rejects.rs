use super::*;

#[test]
fn requires_commit_range_to_cover_the_committed_text() {
    let cases: Vec<EvidenceMutation> = vec![
        Box::new(|e| {
            e.frame_observations.committed_range_start = 9;
            e.frame_observations.committed_range_end = 15;
        }),
        Box::new(|e| {
            e.frame_observations.committed_range_start = 1;
            e.frame_observations.committed_range_end = 9;
        }),
        Box::new(|e| e.frame_observations.committed_range_end = 8),
    ];
    for mutate in cases {
        let mut evidence = artifact();
        mutate(&mut evidence);
        let evidence = reseal(evidence);
        assert_eq!(
            evidence.verify(&expectations(&evidence)),
            Err(NativeImeVerificationError::InvalidTranscript)
        );
    }
}

#[test]
fn requires_hit_queries_and_target_bounds_inside_measurement() {
    let cases: Vec<EvidenceMutation> = vec![
        Box::new(|e| e.frame_observations.hit_tests[0].query_x = 100),
        Box::new(|e| e.frame_observations.hit_tests[0].target_bounds.x = 95),
        Box::new(|e| {
            e.frame_observations.hit_tests[0].target_bounds.x = u32::MAX;
            e.frame_observations.hit_tests[0].target_bounds.width = 1;
        }),
        Box::new(|e| e.frame_observations.hit_tests[0].target = "unknown".to_owned()),
    ];
    for mutate in cases {
        let mut evidence = artifact();
        mutate(&mut evidence);
        let evidence = reseal(evidence);
        assert_eq!(
            evidence.verify(&expectations(&evidence)),
            Err(NativeImeVerificationError::InvalidObservation("hit tests"))
        );
    }
}

#[test]
fn requires_each_target_bounds_size_to_match_its_crop() {
    let mut main_crop = artifact();
    main_crop.rgba_crop.width = 1;
    main_crop.rgba_crop.height = 4;
    let main_crop = reseal(main_crop);
    assert_eq!(
        main_crop.verify(&expectations(&main_crop)),
        Err(NativeImeVerificationError::InvalidObservation("hit tests"))
    );

    let mut control_crop = artifact();
    control_crop.rgba_crop.control_width = 4;
    control_crop.rgba_crop.control_height = 1;
    let control_crop = reseal(control_crop);
    assert_eq!(
        control_crop.verify(&expectations(&control_crop)),
        Err(NativeImeVerificationError::InvalidObservation("hit tests"))
    );
}

#[test]
fn repeated_target_with_different_bounds_cannot_bypass_crop_contract() {
    let mut evidence = artifact();
    let mut repeated = evidence.frame_observations.hit_tests[0].clone();
    repeated.target_bounds.width = 3;
    evidence.frame_observations.hit_tests.push(repeated);
    let evidence = reseal(evidence);
    assert_eq!(
        evidence.verify(&expectations(&evidence)),
        Err(NativeImeVerificationError::InvalidObservation("hit tests"))
    );
}

#[test]
fn requires_caret_to_fit_inside_the_measured_frame() {
    let cases: Vec<EvidenceMutation> = vec![
        Box::new(|e| e.frame_observations.caret.x = 100),
        Box::new(|e| e.frame_observations.caret.y = 24),
        Box::new(|e| e.frame_observations.caret.x = u32::MAX),
        Box::new(|e| e.frame_observations.caret.y = u32::MAX),
    ];
    for mutate in cases {
        let mut evidence = artifact();
        mutate(&mut evidence);
        let evidence = reseal(evidence);
        assert_eq!(
            evidence.verify(&expectations(&evidence)),
            Err(NativeImeVerificationError::InvalidObservation(
                "frame observations"
            ))
        );
    }
}

#[test]
fn rejects_accesskit_bounds_that_overflow_coordinates() {
    let cases: Vec<EvidenceMutation> = vec![
        Box::new(|e| e.frame_observations.accesskit.bounds.x = u32::MAX),
        Box::new(|e| e.frame_observations.accesskit.bounds.y = u32::MAX),
    ];
    for mutate in cases {
        let mut evidence = artifact();
        mutate(&mut evidence);
        let evidence = reseal(evidence);
        assert_eq!(
            evidence.verify(&expectations(&evidence)),
            Err(NativeImeVerificationError::InvalidObservation(
                "frame observations"
            ))
        );
    }
}

#[test]
fn rejects_self_attested_or_synthetic_origin() {
    let mut evidence = artifact();
    evidence.run.origin = "synthetic".to_owned();
    evidence = evidence.seal().unwrap();
    assert_eq!(
        evidence.verify(&expectations(&evidence)),
        Err(NativeImeVerificationError::InvalidOrigin)
    );
}

#[test]
fn rejects_external_digest_mismatch_even_when_payload_is_valid() {
    let evidence = artifact();
    let mut expected = expectations(&evidence);
    expected.attested_artifact_sha256 = hash(99);
    assert_eq!(
        evidence.verify(&expected),
        Err(NativeImeVerificationError::DigestMismatch)
    );
}

#[test]
fn rejects_replay_from_another_run() {
    let evidence = artifact();
    let mut expected = expectations(&evidence);
    expected.run_id = "run-2".to_owned();
    assert_eq!(
        evidence.verify(&expected),
        Err(NativeImeVerificationError::BindingMismatch("run_id"))
    );
}
