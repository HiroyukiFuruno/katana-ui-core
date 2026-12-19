use super::*;

#[test]
fn rejects_invalid_scalar_and_same_crop_control() {
    let mut evidence = artifact();
    evidence.scalar_sequence = vec![0x2b50];
    evidence = evidence.seal().unwrap();
    assert_eq!(
        evidence.verify(&expectations(&evidence)),
        Err(NativeImeVerificationError::InvalidScalars)
    );

    let mut evidence = artifact();
    evidence.rgba_crop.control_rgba_sha256 = evidence.rgba_crop.rgba_sha256.clone();
    evidence = evidence.seal().unwrap();
    assert_eq!(
        evidence.verify(&expectations(&evidence)),
        Err(NativeImeVerificationError::InvalidCrop)
    );
}

#[test]
fn rejects_schema_platform_and_transcript_variants() {
    let cases: Vec<(&str, EvidenceMutation)> = vec![
        ("schema", Box::new(|e| e.schema_version = "old".to_owned())),
        ("platform", Box::new(|e| e.platform = "plan9".to_owned())),
        ("order", Box::new(|e| e.ime.preedit_sequence = 3)),
        ("latin", Box::new(|e| e.ime.commit = "english".to_owned())),
        (
            "commit mismatch",
            Box::new(|e| e.frame_observations.committed_text = "別".to_owned()),
        ),
    ];
    for (name, mutate) in cases {
        let mut evidence = artifact();
        mutate(&mut evidence);
        evidence = evidence.seal().unwrap();
        assert!(evidence.verify(&expectations(&evidence)).is_err(), "{name}");
    }
}

#[test]
fn rejects_observation_and_pixel_variants() {
    let cases: Vec<(&str, EvidenceMutation)> = vec![
        (
            "transparent chromatic",
            Box::new(|e| e.rgba_crop.pixels[0] = [255, 0, 0, 0]),
        ),
        (
            "overflow dimensions",
            Box::new(|e| e.rgba_crop.width = u32::MAX),
        ),
        (
            "crop hash",
            Box::new(|e| e.rgba_crop.rgba_sha256 = "x".repeat(64)),
        ),
        (
            "measurement hash",
            Box::new(|e| e.observations.measurement_sha256 = "f".repeat(64)),
        ),
        (
            "bad hit byte",
            Box::new(|e| e.frame_observations.hit_tests[0].range_start = 10),
        ),
        (
            "accesskit role",
            Box::new(|e| e.frame_observations.accesskit.role = "Button".to_owned()),
        ),
    ];
    for (name, mutate) in cases {
        let mut evidence = artifact();
        mutate(&mut evidence);
        evidence = evidence.seal().unwrap();
        assert!(evidence.verify(&expectations(&evidence)).is_err(), "{name}");
    }
}

#[test]
fn rejects_crop_dimensions_and_pixel_count_mismatches_after_sealing() {
    let cases: Vec<(&str, EvidenceMutation)> = vec![
        ("width pixel count", Box::new(|e| e.rgba_crop.width = 3)),
        ("zero height", Box::new(|e| e.rgba_crop.height = 0)),
        (
            "control width pixel count",
            Box::new(|e| e.rgba_crop.control_width = 3),
        ),
        (
            "zero control height",
            Box::new(|e| e.rgba_crop.control_height = 0),
        ),
        (
            "pixel count",
            Box::new(|e| {
                e.rgba_crop.pixels.pop();
            }),
        ),
        (
            "control pixel count",
            Box::new(|e| {
                e.rgba_crop.control_pixels.pop();
            }),
        ),
    ];
    for (name, mutate) in cases {
        let mut evidence = artifact();
        mutate(&mut evidence);
        evidence = evidence.seal().unwrap();
        assert_eq!(
            evidence.verify(&expectations(&evidence)),
            Err(NativeImeVerificationError::InvalidCrop),
            "{name}"
        );
    }
}

#[test]
fn rejects_empty_external_expectations_and_ids() {
    let evidence = artifact();
    let mut expected = expectations(&evidence);
    expected.revision.clear();
    assert_eq!(
        evidence.verify(&expected),
        Err(NativeImeVerificationError::BindingMismatch("revision"))
    );
    let mut evidence = artifact();
    evidence.frame_observations.frame_id.clear();
    evidence = evidence.seal().unwrap();
    assert_eq!(
        evidence.verify(&expectations(&evidence)),
        Err(NativeImeVerificationError::InvalidObservation(
            "frame observations"
        ))
    );
}

#[test]
fn rejects_invalid_observation_hashes_and_accesskit_dimensions() {
    let fields: Vec<EvidenceMutation> = vec![
        Box::new(|e| e.observations.caret_sha256 = "bad".to_owned()),
        Box::new(|e| e.observations.hit_test_sha256 = "bad".to_owned()),
        Box::new(|e| e.observations.accesskit_sha256 = "bad".to_owned()),
        Box::new(|e| e.observations.frame_sha256 = "bad".to_owned()),
        Box::new(|e| e.observations.root_sha256 = "bad".to_owned()),
        Box::new(|e| e.observations.receipt_sha256 = "bad".to_owned()),
        Box::new(|e| e.observations.font_file_sha256 = "bad".to_owned()),
        Box::new(|e| e.observations.font_catalog_sha256 = "bad".to_owned()),
        Box::new(|e| e.frame_observations.accesskit.bounds.width = 0),
        Box::new(|e| e.frame_observations.accesskit.bounds.height = 0),
        Box::new(|e| e.frame_observations.accesskit.value = "other".to_owned()),
        Box::new(|e| e.frame_observations.accesskit.role = "Button".to_owned()),
    ];
    for mutate in fields {
        let mut evidence = artifact();
        mutate(&mut evidence);
        evidence = evidence.seal().unwrap();
        assert!(evidence.verify(&expectations(&evidence)).is_err());
    }
}
