use super::*;

pub(super) fn metadata_receipt_with_semantics(
    stage: &str,
    width: u32,
    height: u32,
    motion_semantics: Option<MotionFrameSemanticEvidence>,
) -> OpaqueRootArtifactReceipt {
    let root_record_hash = format!("record-{stage}");
    let artifact = FullRootArtifact::from_test_parts(
        stage.to_owned(),
        Path::new("missing.png").to_path_buf(),
        Path::new("missing.manifest.json").to_path_buf(),
        width,
        height,
        root_record_hash,
        "pixel".into(),
        "png".into(),
    );
    OpaqueRootArtifactReceipt::from_test_parts(artifact, motion_semantics)
}

#[test]
fn semantic_evidence_must_come_from_related_complete_motion_receipts() {
    let root = temp_dir("semantic");
    let sequence = variable_sequence(&root);
    let summary =
        semantic_evidence(sequence.receipts()).expect("complete sequence should summarize");
    assert_eq!(summary.root_record_hash, "record-frame-001");
    assert_eq!(
        summary.root_record_hashes,
        ["record-frame-000", "record-frame-001"]
    );
    let mut unrelated = valid_motion_semantics("record-unrelated", true, true);
    assert_missing_and_unrelated_semantics(&unrelated);
    unrelated.root_record_hash = "record-frame-000".into();
    assert_invalid_star_semantics(&unrelated);
    assert_invalid_accesskit_semantics(&unrelated);
    let complete = metadata_receipt_with_semantics("frame-000", 1, 1, Some(unrelated));
    let single_root =
        semantic_evidence(&[complete]).expect("one frame may carry all semantic facts");
    assert_eq!(single_root.root_record_hashes, ["record-frame-000"]);
    assert_semantic_serializer_rejects_non_string_keys();
}

pub(super) fn assert_invalid_star_semantics(base: &MotionFrameSemanticEvidence) {
    for invalid in [
        MotionFrameSemanticEvidence {
            star_scalar_sequence: vec![0x2b50],
            ..base.clone()
        },
        MotionFrameSemanticEvidence {
            star_chromatic_pixel_count: 0,
            ..base.clone()
        },
        MotionFrameSemanticEvidence {
            star_hit_test_seen: false,
            ..base.clone()
        },
    ] {
        let receipt = metadata_receipt_with_semantics("frame-000", 1, 1, Some(invalid));
        assert!(matches!(
            semantic_evidence(&[receipt]),
            Err(VariableViewportMotionArtifactError::InvalidSemanticEvidence(_))
        ));
    }
}

pub(super) fn assert_invalid_accesskit_semantics(base: &MotionFrameSemanticEvidence) {
    assert_invalid_accesskit_presence(base);
    assert_invalid_accesskit_node_shape(base);
    assert_invalid_accesskit_values(base);
    assert_invalid_accesskit_bounds(base);
}

pub(super) fn assert_invalid_accesskit_presence(base: &MotionFrameSemanticEvidence) {
    assert_invalid_semantic_cases([
        MotionFrameSemanticEvidence {
            ime_preedit_event_seen: false,
            ..base.clone()
        },
        MotionFrameSemanticEvidence {
            ime_commit_event_seen: false,
            ..base.clone()
        },
        MotionFrameSemanticEvidence {
            accesskit_snapshot_hash: String::new(),
            ..base.clone()
        },
        MotionFrameSemanticEvidence {
            accesskit_text_input_nodes: Vec::new(),
            ..base.clone()
        },
    ]);
}

pub(super) fn assert_invalid_accesskit_values(base: &MotionFrameSemanticEvidence) {
    let valid = valid_accesskit_text_input_node();
    assert_invalid_semantic_cases([
        MotionFrameSemanticEvidence {
            accesskit_text_input_nodes: vec![AccessKitTextInputNode {
                scalar_sequence: vec![0x2b50],
                ..valid.clone()
            }],
            ..base.clone()
        },
        MotionFrameSemanticEvidence {
            accesskit_text_input_nodes: vec![AccessKitTextInputNode {
                value: Some("別の入力".to_owned()),
                scalar_sequence: "別の入力".chars().map(u32::from).collect(),
                ..valid.clone()
            }],
            ..base.clone()
        },
    ]);
}

pub(super) fn assert_invalid_accesskit_bounds(base: &MotionFrameSemanticEvidence) {
    let valid = valid_accesskit_text_input_node();
    assert_invalid_semantic_cases([
        MotionFrameSemanticEvidence {
            accesskit_text_input_nodes: vec![AccessKitTextInputNode {
                bounds: Some(AccessKitTextInputBounds {
                    x1_bits: 0.0_f64.to_bits(),
                    ..valid.bounds.expect("valid node should define bounds")
                }),
                ..valid.clone()
            }],
            ..base.clone()
        },
        MotionFrameSemanticEvidence {
            accesskit_text_input_nodes: vec![AccessKitTextInputNode {
                bounds: Some(AccessKitTextInputBounds {
                    x0_bits: f64::NAN.to_bits(),
                    ..valid.bounds.expect("valid node should define bounds")
                }),
                ..valid
            }],
            ..base.clone()
        },
    ]);
}

pub(super) fn assert_invalid_semantic_cases(
    invalids: impl IntoIterator<Item = MotionFrameSemanticEvidence>,
) {
    for invalid in invalids {
        let receipt = metadata_receipt_with_semantics("frame-000", 1, 1, Some(invalid));
        assert!(matches!(
            semantic_evidence(&[receipt]),
            Err(VariableViewportMotionArtifactError::InvalidSemanticEvidence(_))
        ));
    }
}
