use super::*;

fn receipt(stage: &str) -> OpaqueRootArtifactReceipt {
    FullRootArtifact::from_test_parts(
        stage.to_owned(),
        std::path::PathBuf::from(format!("{stage}.png")),
        std::path::PathBuf::from(format!("{stage}.manifest.json")),
        1,
        1,
        "record".to_owned(),
        "pixel".to_owned(),
        "png".to_owned(),
    )
    .into()
}

#[test]
fn opaque_receipt_sequence_preserves_order_and_rejects_stage_mismatch() {
    let mut sequence = OpaqueMotionReceiptSequence::new();
    assert!(sequence.is_empty());
    sequence
        .push("frame-000", receipt("frame-000"))
        .expect("matching stage must append");
    assert_eq!(sequence.len(), 1);
    assert_eq!(sequence.receipts()[0].stage_id(), "frame-000");
    assert_eq!(sequence.receipts()[0].artifact().width(), 1);

    let error = sequence
        .push("frame-001", receipt("wrong"))
        .expect_err("mismatched stage must fail closed");
    assert!(error.to_string().contains("frame-001"));
    let _: &dyn std::error::Error = &error;
}

#[test]
fn opaque_receipt_writer_error_display_preserves_typed_source() {
    let error = OpaqueRootArtifactReceiptError::Artifact(FullRootArtifactError::InvalidStageId);
    assert!(
        error
            .to_string()
            .contains("opaque root artifact receipt failed")
    );
    let _: &dyn std::error::Error = &error;
    let _ = OpaqueRootArtifactReceiptWriter::new();
}

#[test]
fn opaque_receipt_equality_ignores_private_semantic_cache() {
    let artifact = FullRootArtifact::from_test_parts(
        "frame-000".into(),
        "frame-000.png".into(),
        "frame-000.manifest.json".into(),
        1,
        1,
        "record".into(),
        "pixel".into(),
        "png".into(),
    );
    let without_cache = OpaqueRootArtifactReceipt::from(artifact.clone());
    let with_cache = OpaqueRootArtifactReceipt::from_test_parts(
        artifact,
        Some(MotionFrameSemanticEvidence {
            root_record_hash: "record".into(),
            star_scalar_sequence: vec![0x2b50, 0xfe0f],
            star_chromatic_pixel_count: 1,
            control_star_chromatic_pixel_count: 0,
            star_hit_test_seen: true,
            ime_preedit_event_seen: true,
            ime_commit_event_seen: true,
            expected_accesskit_text_input_value: "⭐️入力".into(),
            accesskit_text_input_nodes: Vec::new(),
            accesskit_snapshot_hash: "accesskit".into(),
        }),
    );
    assert_eq!(without_cache, with_cache);
}
