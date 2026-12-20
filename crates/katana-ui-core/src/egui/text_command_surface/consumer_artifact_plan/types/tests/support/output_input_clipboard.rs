use super::*;

pub(super) fn assert_input_events(class: GenericInteractionClass, input: &egui::RawInput) {
    match class {
        GenericInteractionClass::TextInput => assert!(matches!(
            input.events.as_slice(),
            [egui::Event::Text(text)] if text == "日本語⭐️"
        )),
        GenericInteractionClass::ImeCommit => assert!(matches!(
            input.events.as_slice(),
            [egui::Event::Ime(egui::ImeEvent::Commit(text))] if text == "日本語⭐️"
        )),
        GenericInteractionClass::Selection
        | GenericInteractionClass::ToolbarActivation
        | GenericInteractionClass::FloatingToolbar
        | GenericInteractionClass::ContextMenu => assert!(input.events.is_empty()),
        GenericInteractionClass::Scroll => assert!(matches!(
            input.events.as_slice(),
            [egui::Event::MouseWheel { .. }]
        )),
        GenericInteractionClass::Search
        | GenericInteractionClass::DiagnosticsScopeActivation
        | GenericInteractionClass::AccessibilityActivation => {
            assert!(input.events.is_empty());
        }
        GenericInteractionClass::ViewportResize | GenericInteractionClass::Clipboard => {
            assert!(input.events.is_empty())
        }
    }
}

#[test]
fn all_generic_interaction_classes_map_to_input_and_viewport() {
    for class in [
        GenericInteractionClass::TextInput,
        GenericInteractionClass::ImeCommit,
        GenericInteractionClass::Selection,
        GenericInteractionClass::Scroll,
        GenericInteractionClass::ToolbarActivation,
        GenericInteractionClass::FloatingToolbar,
        GenericInteractionClass::Search,
        GenericInteractionClass::ContextMenu,
        GenericInteractionClass::DiagnosticsScopeActivation,
        GenericInteractionClass::AccessibilityActivation,
        GenericInteractionClass::ViewportResize,
        GenericInteractionClass::Clipboard,
    ] {
        let input = raw_input(class);
        let expected_size = if class == GenericInteractionClass::ViewportResize {
            RESIZED_STAGE_SIZE
        } else {
            STANDARD_STAGE_SIZE
        };
        assert_eq!(
            input.screen_rect.expect("stage bounds").size(),
            egui::vec2(expected_size.0, expected_size.1)
        );
        assert_input_events(class, &input);
    }
}

#[test]
fn clipboard_contract_values_retain_only_typed_metadata() {
    let leaf = ConsumerArtifactLeafId::new("clipboard-contract").expect("leaf");
    let request = ConsumerArtifactClipboardRequest::new(
        leaf.clone(),
        ConsumerArtifactClipboardOperation::Paste,
        3,
        8,
        41,
        7,
    );
    let receipt = ConsumerArtifactClipboardReceipt::new(
        ConsumerArtifactClipboardOperation::Paste,
        request.selection_start(),
        request.selection_end(),
        true,
    );

    assert_eq!(request.leaf(), &leaf);
    assert_eq!(
        request.operation(),
        ConsumerArtifactClipboardOperation::Paste
    );
    assert_eq!(request.selection_start(), 3);
    assert_eq!(request.selection_end(), 8);
    assert_eq!(request.root_revision(), 41);
    assert_eq!(request.nonce(), 7);
    assert_eq!(receipt.selection_start(), 3);
    assert_eq!(receipt.selection_end(), 8);
    assert!(receipt.document_changed());
}

#[test]
fn rejected_clipboard_port_error_preserves_the_host_message() {
    let error = ConsumerArtifactClipboardPortError::rejected("clipboard permission denied");

    assert_eq!(error.to_string(), "clipboard permission denied");
    let source: &dyn std::error::Error = &error;
    assert_eq!(source.to_string(), "clipboard permission denied");
}

#[test]
fn opaque_artifact_values_expose_safe_debug_output() {
    let leaf = ConsumerArtifactLeafId::new("leaf-debug").expect("leaf");
    assert_eq!(
        format!("{leaf:?}"),
        "ConsumerArtifactLeafId(\"leaf-debug\")"
    );
    assert_eq!(
        format!("{:?}", binding("leaf-binding", 1)),
        "ConsumerArtifactStageBinding { leaf: ConsumerArtifactLeafId(\"leaf-binding\"), interaction: ImeCommit, effect: NoHostEffect, .. }"
    );
    let receipt = ConsumerArtifactForwardingReceipt {
        leaf,
        stage_id: "consumer-stage-0000".to_owned(),
        root_revision: 1,
        root_identity_fingerprint: sha256(b"debug-root"),
        consumed: false,
        fingerprint: sha256(b"debug-fingerprint"),
    };
    assert_eq!(
        format!("{receipt:?}"),
        "ConsumerArtifactForwardingReceipt(..)"
    );
}

#[test]
fn cleanup_stage_output_removes_only_failed_stage_artifacts() {
    let output_dir = super::super::temp_dir("cleanup-stage-output");
    for suffix in [".png", ".manifest.json", ".consumer-artifact.json"] {
        std::fs::write(
            output_dir.join(format!("consumer-stage-0000{suffix}")),
            b"partial artifact",
        )
        .expect("partial artifact fixture");
    }
    let unrelated = output_dir.join("consumer-stage-0001.png");
    std::fs::write(&unrelated, b"other stage").expect("other-stage fixture");

    cleanup_stage_output(&output_dir, "consumer-stage-0000").expect("cleanup succeeds");
    for suffix in [".png", ".manifest.json", ".consumer-artifact.json"] {
        assert!(
            !output_dir
                .join(format!("consumer-stage-0000{suffix}"))
                .exists()
        );
    }
    assert!(unrelated.exists());
}

#[test]
fn cleanup_stage_output_keeps_a_non_file_failure_typed() {
    let output_dir = super::super::temp_dir("cleanup-stage-output-error");
    std::fs::create_dir(output_dir.join("consumer-stage-0000.png")).expect("directory fixture");

    assert!(matches!(
        cleanup_stage_output(&output_dir, "consumer-stage-0000"),
        Err(ConsumerArtifactPlanError::Artifact(_))
    ));
}
