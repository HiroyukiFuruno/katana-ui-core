use super::*;

pub(super) fn test_raster_config(
    emoji_candidates: Vec<std::path::PathBuf>,
    emoji_candidate_sha256: Vec<PlatformFontSha256>,
) -> crate::text_raster::PlatformTextRasterConfig {
    crate::text_raster::PlatformTextRasterConfig {
        proportional_candidates: Vec::new(),
        monospace_candidates: Vec::new(),
        emoji_candidates,
        emoji_candidate_sha256,
        cache_capacity: 1,
    }
}

#[test]
fn pin_first_readable_emoji_candidate_skips_unreadable_candidates() {
    let path = std::env::temp_dir().join(format!(
        "kuc-unicode-evidence-readable-{}",
        std::process::id()
    ));
    std::fs::write(&path, b"test emoji font").expect("test font should be readable");
    let missing = path.with_extension("missing");
    let mut config = test_raster_config(vec![missing, path.clone()], Vec::new());

    pin_first_readable_emoji_candidate(&mut config);

    assert_eq!(config.emoji_candidates, vec![path.clone()]);
    assert_eq!(
        config.emoji_candidate_sha256,
        vec![PlatformFontSha256::digest(b"test emoji font")]
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn pin_first_readable_emoji_candidate_leaves_unreadable_candidates_unpinned() {
    let missing = std::env::temp_dir().join(format!(
        "kuc-unicode-evidence-missing-{}",
        std::process::id()
    ));
    let mut config = test_raster_config(vec![missing.clone()], Vec::new());

    pin_first_readable_emoji_candidate(&mut config);

    assert_eq!(config.emoji_candidates, vec![missing]);
    assert!(config.emoji_candidate_sha256.is_empty());
}

#[test]
fn pin_first_readable_emoji_candidate_preserves_an_existing_pin() {
    let candidate = std::env::temp_dir().join(format!(
        "kuc-unicode-evidence-pinned-{}",
        std::process::id()
    ));
    let existing_hash = PlatformFontSha256::digest(b"existing pin");
    let mut config = test_raster_config(vec![candidate.clone()], vec![existing_hash]);

    pin_first_readable_emoji_candidate(&mut config);

    assert_eq!(config.emoji_candidates, vec![candidate]);
    assert_eq!(config.emoji_candidate_sha256, vec![existing_hash]);
}

#[test]
fn pin_first_readable_emoji_candidate_replaces_a_stale_declared_pin() {
    let path = std::env::temp_dir().join(format!(
        "kuc-unicode-evidence-stale-pin-{}",
        std::process::id()
    ));
    let bytes = b"different noto color emoji build";
    std::fs::write(&path, bytes).expect("test font should be readable");
    let mut config = test_raster_config(
        vec![path.clone()],
        vec![PlatformFontSha256::digest(b"known release pin")],
    );

    pin_first_readable_emoji_candidate(&mut config);

    assert_eq!(config.emoji_candidates, vec![path.clone()]);
    assert_eq!(
        config.emoji_candidate_sha256,
        vec![PlatformFontSha256::digest(bytes)]
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn unavailable_unicode_evidence_preserves_a_public_typed_error() {
    let mut options = KucUnicodeColorGlyphEvidenceOptions::default();
    options.config.proportional_candidates.clear();
    options.config.monospace_candidates.clear();
    options.config.emoji_candidates = vec![std::path::PathBuf::from(
        "/kuc-test-font-catalog/missing-color-emoji.ttf",
    )];
    options.config.emoji_candidate_sha256.clear();

    let error =
        capture_unicode_evidence_typed(options).expect_err("missing emoji must fail closed");

    assert!(matches!(
        error,
        ConsumerArtifactPlanExecutionError::UnicodeEvidence(
            KucUnicodeColorGlyphEvidenceError::ColorEmojiUnavailable { .. }
        )
    ));
}

#[test]
fn typed_execution_error_displays_and_maps_both_error_kinds() {
    let unicode = ConsumerArtifactPlanExecutionError::UnicodeEvidence(
        KucUnicodeColorGlyphEvidenceError::InvalidCaret,
    );
    assert_eq!(
        unicode.to_string(),
        "consumer artifact unicode evidence failed: InvalidCaret"
    );
    assert!(matches!(
        unicode.into_legacy(),
        ConsumerArtifactPlanError::UnicodeEvidence(message)
            if message == "InvalidCaret"
    ));

    let plan = ConsumerArtifactPlanExecutionError::Plan(ConsumerArtifactPlanError::MissingFrame);
    assert_eq!(
        plan.to_string(),
        "consumer artifact stage did not produce a frame"
    );
    assert!(matches!(
        plan.into_legacy(),
        ConsumerArtifactPlanError::MissingFrame
    ));
}

impl serde::Serialize for FailingSerialization {
    fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        Err(<S::Error as serde::ser::Error>::custom(
            "intentional Unicode failure",
        ))
    }
}

#[test]
fn unicode_evidence_value_maps_serialization_failure_to_a_typed_error() {
    assert!(matches!(
        unicode_evidence_value(FailingSerialization),
        Err(ConsumerArtifactPlanError::UnicodeEvidence(message))
            if message == "intentional Unicode failure"
    ));
}
