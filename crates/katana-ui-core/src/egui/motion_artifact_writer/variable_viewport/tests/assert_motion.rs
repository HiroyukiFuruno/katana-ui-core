use super::*;

pub(super) fn assert_invalid_accesskit_node_shape(base: &MotionFrameSemanticEvidence) {
    let valid = valid_accesskit_text_input_node();
    assert_invalid_semantic_cases([
        MotionFrameSemanticEvidence {
            accesskit_text_input_nodes: vec![AccessKitTextInputNode {
                value: None,
                ..valid.clone()
            }],
            ..base.clone()
        },
        MotionFrameSemanticEvidence {
            accesskit_text_input_nodes: vec![AccessKitTextInputNode {
                bounds: None,
                ..valid.clone()
            }],
            ..base.clone()
        },
        MotionFrameSemanticEvidence {
            accesskit_text_input_nodes: vec![AccessKitTextInputNode {
                role: AccessKitTextInputRole::Other,
                ..valid.clone()
            }],
            ..base.clone()
        },
        MotionFrameSemanticEvidence {
            accesskit_text_input_nodes: vec![valid.clone(), valid.clone()],
            ..base.clone()
        },
    ]);
}

pub(super) fn assert_semantic_serializer_rejects_non_string_keys() {
    let error = serde_json::to_vec(&std::collections::BTreeMap::from([(
        vec![1_u8, 2],
        "value",
    )]))
    .expect_err("byte-array JSON keys should be rejected");
    assert!(matches!(
        semantic::semantic_serialization_error(error),
        VariableViewportMotionArtifactError::InvalidSemanticEvidence(_)
    ));
}

pub(super) fn capture_resize_motion_sequence(
    plan: &crate::egui::text_command_surface::FullTextCommandSurfaceMotionPlan,
    root: &mut crate::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    artifact_root: &Path,
) -> OpaqueMotionReceiptSequence {
    use crate::egui::OpaqueRootArtifactReceiptWriter;
    use crate::egui::text_command_surface::FullTextCommandSurfaceScenarioId;
    let mut sequence = OpaqueMotionReceiptSequence::new();
    let mut continuation = None;
    for (index, motion_frame) in plan
        .frames()
        .iter()
        .filter(|frame| frame.scenario_id() == FullTextCommandSurfaceScenarioId::ResizeScrollIme)
        .enumerate()
    {
        let mut input = egui::RawInput::default();
        motion_frame
            .apply_to(&mut input, &mut continuation)
            .expect("resize/IME stage should apply without an opaque continuation");
        let mut captured = None;
        crate::egui::run_ui_discard(context, input, |ui| {
            captured = Some(root.show(ui));
        });
        let frame = captured
            .expect("egui should invoke the retained root")
            .expect("resize root should render");
        motion_frame
            .capture_continuation(frame.interaction_locator(), &mut continuation)
            .expect("resize stages should not require a continuation");
        let stage = format!("frame-{index:03}");
        let receipt = OpaqueRootArtifactReceiptWriter::new()
            .write(&frame, artifact_root, &stage)
            .expect("same-frame receipt and semantic evidence should write");
        sequence
            .push(&stage, receipt)
            .expect("motion receipt should append in order");
    }
    sequence
}

pub(super) fn assert_real_motion_semantics(sequence: &OpaqueMotionReceiptSequence) {
    let viewports = sequence
        .receipts()
        .iter()
        .map(|receipt| (receipt.artifact().width(), receipt.artifact().height()))
        .collect::<std::collections::BTreeSet<_>>();
    assert!(
        viewports.len() > 1,
        "resize scenario must vary viewport size"
    );
    let summary =
        semantic_evidence(sequence.receipts()).expect("real motion evidence should summarize");
    assert_eq!(summary.star_scalar_sequence, vec![0x2b50, 0xfe0f]);
    assert_eq!(summary.hit_test_count, 1);
    assert!(!summary.accesskit_snapshot_hash.is_empty());
    assert!(summary.ime_preedit_event_seen && summary.ime_commit_event_seen);
    assert!(
        summary.root_record_hashes.len() >= 3,
        "star, preedit, and commit must bind their actual sequence frames"
    );
    assert!(summary.root_record_hashes.iter().all(|root| {
        sequence
            .receipts()
            .iter()
            .any(|receipt| receipt.artifact().root_record_hash() == root)
    }));
}
