use super::*;

pub(super) fn hash(seed: u8) -> String {
    format!("{seed:02x}{:0>62}", "")
}

pub(super) fn artifact() -> NativeImeEvidenceArtifact {
    let rgba_crop = RgbaCropObservation {
        width: 2,
        height: 2,
        pixels: vec![
            [255, 0, 0, 255],
            [0, 255, 0, 255],
            [0, 0, 255, 255],
            [1, 1, 1, 255],
        ],
        control_width: 2,
        control_height: 2,
        control_pixels: vec![[1, 1, 1, 255]; 4],
        has_colored_pixels: false,
        rgba_sha256: String::new(),
        control_rgba_sha256: String::new(),
    }
    .seal()
    .unwrap();
    let frame_observations = NativeFrameObservations {
        final_text: "日本語⭐️ ☆".to_owned(),
        committed_text: "日本語".to_owned(),
        committed_range_start: 0,
        committed_range_end: 9,
        measurement_width: 100,
        measurement_height: 24,
        caret: Bounds {
            x: 10,
            y: 2,
            width: 1,
            height: 20,
        },
        hit_tests: vec![
            HitTestObservation {
                target: "⭐️".to_owned(),
                target_bounds: Bounds {
                    x: 0,
                    y: 0,
                    width: 2,
                    height: 2,
                },
                range_start: 9,
                range_end: 15,
                query_x: 0,
                query_y: 0,
            },
            HitTestObservation {
                target: "☆".to_owned(),
                target_bounds: Bounds {
                    x: 0,
                    y: 0,
                    width: 2,
                    height: 2,
                },
                range_start: 16,
                range_end: 19,
                query_x: 1,
                query_y: 1,
            },
        ],
        accesskit: AccessKitObservation {
            role: "MultilineTextInput".to_owned(),
            value: "日本語⭐️ ☆".to_owned(),
            bounds: Bounds {
                x: 0,
                y: 0,
                width: 100,
                height: 24,
            },
            node_id: 1,
        },
        root_id: "root-1".to_owned(),
        frame_id: "frame-1".to_owned(),
    };
    let (measurement_sha256, caret_sha256, hit_test_sha256, accesskit_sha256) =
        frame_observations.observation_hashes().unwrap();
    NativeImeEvidenceArtifact {
        schema_version: SCHEMA_VERSION.to_owned(),
        revision: "rev-81".to_owned(),
        platform: "linux".to_owned(),
        run: NativeRunBinding {
            run_id: "run-1".to_owned(),
            challenge: "challenge-1".to_owned(),
            producer_id: "kuc-producer".to_owned(),
            runner_id: "runner-1".to_owned(),
            input_method: "Japanese IME".to_owned(),
            origin: "os-native".to_owned(),
        },
        ime: NativeImeTranscript {
            preedit: "にほんご".to_owned(),
            commit: "日本語".to_owned(),
            preedit_sequence: 1,
            commit_sequence: 2,
        },
        scalar_sequence: vec![0x2b50, 0xfe0f],
        rgba_crop,
        observations: NativeObservationHashes {
            measurement_sha256,
            caret_sha256,
            hit_test_sha256,
            accesskit_sha256,
            frame_sha256: hash(7),
            root_sha256: hash(8),
            receipt_sha256: hash(9),
            font_file_sha256: hash(10),
            font_catalog_sha256: hash(11),
            root_id: "root-1".to_owned(),
            frame_id: "frame-1".to_owned(),
        },
        frame_observations,
        artifact_sha256: String::new(),
    }
    .seal()
    .unwrap()
}

pub(super) fn expectations(
    artifact: &NativeImeEvidenceArtifact,
) -> NativeImeVerificationExpectations {
    NativeImeVerificationExpectations {
        revision: artifact.revision.clone(),
        platform: artifact.platform.clone(),
        run_id: artifact.run.run_id.clone(),
        challenge: artifact.run.challenge.clone(),
        producer_id: artifact.run.producer_id.clone(),
        runner_id: artifact.run.runner_id.clone(),
        attested_artifact_sha256: artifact.artifact_sha256.clone(),
    }
}

pub(super) fn reseal(mut evidence: NativeImeEvidenceArtifact) -> NativeImeEvidenceArtifact {
    evidence.rgba_crop = evidence.rgba_crop.seal().unwrap();
    let (measurement_sha256, caret_sha256, hit_test_sha256, accesskit_sha256) =
        evidence.frame_observations.observation_hashes().unwrap();
    evidence.observations.measurement_sha256 = measurement_sha256;
    evidence.observations.caret_sha256 = caret_sha256;
    evidence.observations.hit_test_sha256 = hit_test_sha256;
    evidence.observations.accesskit_sha256 = accesskit_sha256;
    evidence.seal().unwrap()
}

#[test]
fn verifies_one_fresh_native_run() {
    let evidence = artifact();
    assert_eq!(evidence.verify(&expectations(&evidence)), Ok(()));
}
