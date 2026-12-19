#![cfg(feature = "native-ime-evidence")]

type EvidenceMutation = Box<dyn Fn(&mut NativeImeEvidenceArtifact)>;

type ExpectationsMutation = Box<dyn Fn(&mut NativeImeVerificationExpectations)>;

use katana_ui_core::native_ime_evidence::{
    AccessKitObservation, Bounds, HitTestObservation, NativeFrameObservations,
    NativeImeEvidenceArtifact, NativeImeTranscript, NativeImeVerificationError,
    NativeImeVerificationExpectations, NativeObservationHashes, NativeRunBinding,
    RgbaCropObservation, SCHEMA_VERSION,
};

#[test]
fn rejects_missing_binding_fields_and_invalid_artifact_digest() {
    let fields: Vec<(&str, EvidenceMutation)> = vec![
        ("revision", Box::new(|e| e.revision.clear())),
        ("run_id", Box::new(|e| e.run.run_id.clear())),
        ("challenge", Box::new(|e| e.run.challenge.clear())),
        ("producer_id", Box::new(|e| e.run.producer_id.clear())),
        ("runner_id", Box::new(|e| e.run.runner_id.clear())),
        ("input_method", Box::new(|e| e.run.input_method.clear())),
        ("artifact_sha256", Box::new(|e| e.artifact_sha256.clear())),
    ];
    for (name, mutate) in fields {
        let mut evidence = artifact();
        mutate(&mut evidence);
        let expected = expectations(&evidence);
        assert_eq!(
            evidence.verify(&expected),
            Err(NativeImeVerificationError::MissingField(name)),
            "{name}"
        );
    }

    let mut evidence = artifact();
    evidence.platform.clear();
    assert_eq!(
        evidence.verify(&expectations(&evidence)),
        Err(NativeImeVerificationError::UnsupportedPlatform)
    );

    let mut evidence = artifact();
    evidence.artifact_sha256 = "z".repeat(64);
    let mut expected = expectations(&evidence);
    expected.attested_artifact_sha256 = evidence.artifact_sha256.clone();
    assert_eq!(
        evidence.verify(&expected),
        Err(NativeImeVerificationError::InvalidHash("artifact_sha256"))
    );

    let mut evidence = artifact();
    evidence.artifact_sha256 = "0".repeat(64);
    let expected = expectations(&evidence);
    assert_eq!(
        evidence.verify(&expected),
        Err(NativeImeVerificationError::InvalidHash("artifact_sha256"))
    );
}

#[test]
fn rejects_each_external_binding_and_observation_identity_mismatch() {
    let bindings: Vec<(&str, ExpectationsMutation)> = vec![
        ("platform", Box::new(|e| e.platform = "macos".to_owned())),
        ("challenge", Box::new(|e| e.challenge = "other".to_owned())),
        (
            "producer_id",
            Box::new(|e| e.producer_id = "other".to_owned()),
        ),
        ("runner_id", Box::new(|e| e.runner_id = "other".to_owned())),
    ];
    for (name, mutate) in bindings {
        let evidence = artifact();
        let mut expected = expectations(&evidence);
        mutate(&mut expected);
        assert_eq!(
            evidence.verify(&expected),
            Err(NativeImeVerificationError::BindingMismatch(name)),
            "{name}"
        );
    }

    let mut evidence = artifact();
    evidence.observations.root_id = "other-root".to_owned();
    let expected = expectations(&evidence);
    assert_eq!(
        evidence.verify(&expected),
        Err(NativeImeVerificationError::InvalidObservation(
            "frame observations"
        ))
    );
}

#[test]
fn rejects_hit_target_ranges_that_do_not_cover_the_declared_scalar() {
    let cases: Vec<EvidenceMutation> = vec![
        Box::new(|e| e.frame_observations.hit_tests[0].range_end = 14),
        Box::new(|e| e.frame_observations.hit_tests[0].target = "☆".to_owned()),
        Box::new(|e| e.frame_observations.hit_tests[1].target = "⭐️".to_owned()),
        Box::new(|e| e.frame_observations.hit_tests[0].range_start = 1),
        Box::new(|e| e.frame_observations.hit_tests[1].range_end = 200),
    ];
    for mutate in cases {
        let mut evidence = artifact();
        mutate(&mut evidence);
        evidence = evidence.seal().unwrap();
        assert_eq!(
            evidence.verify(&expectations(&evidence)),
            Err(NativeImeVerificationError::InvalidObservation("hit tests"))
        );
    }
}

#[path = "native_ime_evidence_contract/hash.rs"]
mod hash;
use hash::{artifact, expectations, hash, reseal};

#[path = "native_ime_evidence_contract/requires_bounds_rejects.rs"]
mod requires_bounds_rejects;

#[path = "native_ime_evidence_contract/rejects_crop_invalid.rs"]
mod rejects_crop_invalid;
