use super::{
    capture_unicode_evidence_typed, pin_first_readable_emoji_candidate,
    remove_catalog_face_source_path, unicode_evidence_value,
};

use crate::egui::text_command_surface::consumer_artifact_plan::{
    ConsumerArtifactPlanError, ConsumerArtifactPlanExecutionError,
};

use crate::egui::text_command_surface::{
    KucUnicodeColorGlyphEvidenceError, KucUnicodeColorGlyphEvidenceOptions,
};

use crate::text_raster::PlatformFontSha256;

#[test]
fn published_unicode_evidence_removes_the_host_font_path() {
    let mut published = serde_json::json!({
        "catalog_face": {
            "family": "Noto Color Emoji",
            "source_file_path": "/Users/example/Library/Fonts/NotoColorEmoji.ttf",
            "raw_file_sha256": "hash"
        }
    });

    remove_catalog_face_source_path(&mut published).expect("path should be removed");

    assert!(published["catalog_face"]["source_file_path"].is_null());
    assert_eq!(
        published["catalog_face"]["raw_file_sha256"],
        serde_json::json!("hash")
    );
}

#[test]
fn published_unicode_evidence_rejects_a_missing_catalog_face() {
    let mut published = serde_json::json!({});

    assert!(matches!(
        remove_catalog_face_source_path(&mut published),
        Err(ConsumerArtifactPlanError::UnicodeEvidence(message))
            if message == "Unicode evidence catalog face is missing"
    ));
}

#[test]
fn published_unicode_evidence_rejects_a_catalog_face_without_a_path() {
    let mut published = serde_json::json!({"catalog_face": {"family": "Noto Color Emoji"}});

    assert!(matches!(
        remove_catalog_face_source_path(&mut published),
        Err(ConsumerArtifactPlanError::UnicodeEvidence(message))
            if message == "Unicode evidence catalog face source path is missing"
    ));
}

struct FailingSerialization;

#[path = "tests/candidate_emoji_first.rs"]
mod candidate_emoji_first;
