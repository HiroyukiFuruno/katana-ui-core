use super::super::support::{cleanup_stage_output, raw_input, sha256};

use super::super::*;

use super::{binding, token};

const STANDARD_STAGE_SIZE: (f32, f32) = (1280.0, 720.0);

const RESIZED_STAGE_SIZE: (f32, f32) = (900.0, 520.0);

#[test]
fn public_error_messages_are_stable() {
    let cases = [
        (
            ConsumerArtifactPlanError::UnsupportedSchemaVersion(99),
            "unsupported consumer artifact schema version 99",
        ),
        (
            ConsumerArtifactPlanError::UnsupportedEffectClass(GenericEffectClass::OpaqueForwarding),
            "opaque forwarding is unsupported by consumer artifact plans",
        ),
        (
            ConsumerArtifactPlanError::EmptyPlan,
            "consumer artifact plan is empty",
        ),
        (
            ConsumerArtifactPlanError::InvalidLeafId,
            "consumer artifact leaf id is invalid",
        ),
        (
            ConsumerArtifactPlanError::DuplicateLeaf("leaf-duplicate".to_owned()),
            "duplicate consumer artifact leaf leaf-duplicate",
        ),
        (
            ConsumerArtifactPlanError::RevisionOverflow,
            "consumer artifact revision overflow",
        ),
        (
            ConsumerArtifactPlanError::StaleRevision {
                stage: 2,
                expected: 5,
                actual: 3,
            },
            "stage 2 revision 3 does not match expected 5",
        ),
        (
            ConsumerArtifactPlanError::StageAlreadyConsumed(7),
            "consumer artifact stage 7 was already consumed",
        ),
        (
            ConsumerArtifactPlanError::IncompleteStageSequence,
            "consumer artifact stages must be executed in full sequence",
        ),
        (
            ConsumerArtifactPlanError::StageExecutionFailed(7),
            "consumer artifact stage 7 failed after root mutation",
        ),
        (
            ConsumerArtifactPlanError::PlanComplete,
            "consumer artifact plan is complete",
        ),
        (
            ConsumerArtifactPlanError::TokenRootMismatch,
            "consumer artifact token does not match retained root",
        ),
        (
            ConsumerArtifactPlanError::Root("kuc root".into()),
            "consumer artifact root failed: kuc root",
        ),
        (
            ConsumerArtifactPlanError::ExistingMedia(std::path::PathBuf::from("/tmp/artifact")),
            "consumer artifact media already exists: /tmp/artifact",
        ),
        (
            ConsumerArtifactPlanError::MissingFrame,
            "consumer artifact stage did not produce a frame",
        ),
        (
            ConsumerArtifactPlanError::Artifact("artifact fail".into()),
            "consumer artifact write failed: artifact fail",
        ),
        (
            ConsumerArtifactPlanError::InvalidPng(std::path::PathBuf::from("/tmp/invalid.png")),
            "consumer artifact PNG is invalid: /tmp/invalid.png",
        ),
        (
            ConsumerArtifactPlanError::UnicodeEvidence("unicode fail".into()),
            "consumer artifact unicode evidence failed: unicode fail",
        ),
        (
            ConsumerArtifactPlanError::ReceiptReuse,
            "consumer artifact receipt was reused",
        ),
        (
            ConsumerArtifactPlanError::ReceiptCrossBind,
            "consumer artifact receipt is bound to another stage",
        ),
        (
            ConsumerArtifactPlanError::SearchNavigationRequiresSearchStage,
            "search navigation requires a Search interaction stage",
        ),
        (
            ConsumerArtifactPlanError::UnsupportedClipboardBinding,
            "clipboard operation requires a Clipboard artifact stage",
        ),
        (
            ConsumerArtifactPlanError::ClipboardPortRequired,
            "clipboard artifact stage requires a host clipboard port",
        ),
        (
            ConsumerArtifactPlanError::ClipboardPort("host rejected request".to_owned()),
            "consumer artifact clipboard port failed: host rejected request",
        ),
        (
            ConsumerArtifactPlanError::StaleClipboardResponse,
            "consumer artifact clipboard response is stale or reused",
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(format!("{error}"), expected);
    }
}

mod manifest;

#[test]
fn stage_binding_can_define_distinct_action_target() {
    let binding = ConsumerArtifactStageBinding::new_with_action_target(
        ConsumerArtifactLeafId::new("leaf-1").expect("leaf"),
        "toolbar-action-a",
        GenericInteractionClass::ToolbarActivation,
        GenericEffectClass::NoHostEffect,
        token(1),
    );

    assert_eq!(binding.action_target(), "toolbar-action-a");
}

#[path = "format_error_tests.rs"]
mod format_error_tests;

#[path = "support/output_input_clipboard.rs"]
mod output_input_clipboard;
