use super::super::execution_frame::interaction_error;

#[cfg(target_os = "linux")]
use super::super::execution_frame::{forward_stage_events, show_frame};

use super::super::support::{map_root_error, sha256};

use super::super::text_interactions::{ensure_record_changed, ensure_scroll_changed};

use super::super::unicode_evidence::{
    artifact_unicode_evidence_options, bind_unicode_evidence, capture_unicode_evidence_typed,
};

use super::super::*;

use super::{binding, binding_from_encoder_with_interaction, complete_bindings, temp_dir, token};

#[cfg(target_os = "linux")]
use super::{binding_from_encoder, complete_semantic_bindings};

use crate::egui::text_command_surface::EguiTextCommandSurfaceRootFactoryError;

use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, FullTextCommandSurfaceScenarioSession,
    KucUnicodeColorGlyphEvidenceError, KucUnicodeColorGlyphEvidenceOptions,
    TextCommandSurfaceStyle,
};

#[cfg(target_os = "linux")]
const SHA256_HEX_LENGTH: usize = 64;

#[cfg(target_os = "linux")]
#[derive(Default)]
struct ClipboardFixture {
    delivered: Vec<ConsumerArtifactClipboardOperation>,
    writes: usize,
}

#[cfg(target_os = "linux")]
#[derive(Default)]
struct StaleClipboardFixture {
    first: Option<ConsumerArtifactClipboardRequest>,
}

#[cfg(target_os = "linux")]
struct RejectingClipboardFixture;

#[test]
fn unicode_evidence_commitment_binds_the_executed_stage_and_receipt() {
    let leaf = ConsumerArtifactLeafId::new("unicode-stage").expect("leaf");
    let unicode = r#"{"glyph":"日本語⭐️"}"#.as_bytes();
    let commitment = bind_unicode_evidence(
        unicode,
        "consumer-stage-0000",
        &leaf,
        7,
        "root-record",
        "accesskit-snapshot",
        "receipt",
    );
    assert_ne!(commitment, sha256(unicode));
    assert_ne!(
        commitment,
        bind_unicode_evidence(
            unicode,
            "consumer-stage-0001",
            &leaf,
            7,
            "root-record",
            "accesskit-snapshot",
            "receipt",
        )
    );
    assert_ne!(
        commitment,
        bind_unicode_evidence(
            unicode,
            "consumer-stage-0000",
            &leaf,
            8,
            "root-record-next",
            "accesskit-snapshot-next",
            "receipt-next",
        )
    );
}

#[test]
fn execute_next_with_evidence_error_preserves_unavailable_emoji_cause() {
    let mut options = KucUnicodeColorGlyphEvidenceOptions::default();
    options.config.emoji_candidates = vec![std::path::PathBuf::from(
        "/kuc-test-font-catalog/missing-color-emoji.ttf",
    )];
    options.config.emoji_candidate_sha256.clear();
    let mut plan = ConsumerArtifactPlanIssuer::with_unicode_evidence_options(options.clone())
        .issue(ConsumerArtifactPlanV1::new(
            1,
            complete_bindings(1, b"typed-unavailable-emoji"),
        ))
        .expect("plan should issue");

    let typed = plan.execute_next_with_evidence_error(
        &egui::Context::default(),
        temp_dir("typed-unavailable-emoji").as_path(),
    );
    assert!(matches!(
        typed,
        Err(ConsumerArtifactPlanExecutionError::UnicodeEvidence(
            KucUnicodeColorGlyphEvidenceError::ColorEmojiUnavailable { .. }
        ))
    ));
    assert_eq!(plan.remaining_stage_count(), 10);

    let mut legacy_plan = ConsumerArtifactPlanIssuer::with_unicode_evidence_options(options)
        .issue(ConsumerArtifactPlanV1::new(
            1,
            complete_bindings(1, b"legacy-unavailable-emoji"),
        ))
        .expect("plan should issue");
    let legacy = legacy_plan.execute_next(
        &egui::Context::default(),
        temp_dir("legacy-unavailable-emoji").as_path(),
    );
    assert!(matches!(
        legacy,
        Err(ConsumerArtifactPlanError::UnicodeEvidence(_))
    ));
}

#[path = "execution/issuer_emoji_pin.rs"]
mod issuer_emoji_pin;

#[path = "execution/search_issuer_rejects.rs"]
mod search_issuer_rejects;
#[cfg(target_os = "linux")]
use search_issuer_rejects::assert_stage_evidence;

#[path = "execution/plan_issuer_artifact.rs"]
mod plan_issuer_artifact;

#[path = "execution/issued_plan_artifact.rs"]
mod issued_plan_artifact;

#[path = "execution/clipboard_fixture_plan.rs"]
mod clipboard_fixture_plan;
#[cfg(target_os = "linux")]
use clipboard_fixture_plan::clipboard_bindings;

#[path = "execution/issuer_rejects_interaction.rs"]
mod issuer_rejects_interaction;
