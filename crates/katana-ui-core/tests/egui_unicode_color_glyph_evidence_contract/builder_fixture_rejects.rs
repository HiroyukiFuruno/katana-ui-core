use super::*;

#[test]
fn fixture_builder_accepts_pinned_catalog_face_and_crop_signature() -> Result<(), String> {
    let artifact = KucUnicodeColorGlyphEvidenceBuilder::build(fixture_input())
        .map_err(|error| error.to_string())?;
    assert_eq!(
        artifact.profile.profile_id,
        PlatformFontProfile::Linux.as_str()
    );
    assert_eq!(
        artifact.catalog_face.catalog_fingerprint,
        artifact.profile.catalog_fingerprint
    );
    assert!(artifact.chromatic_pixel_delta > 0);
    assert_ne!(artifact.star.rgba_sha256, artifact.control_star.rgba_sha256);
    Ok(())
}

#[test]
fn fixture_builder_rejects_unpinned_vs16_and_invalid_crops() {
    let mut unpinned = fixture_input();
    unpinned.catalog_policy.emoji_candidates[0].expected_raw_file_sha256 = None;
    unpinned.face.catalog_fingerprint = unpinned.catalog_policy.fingerprint();
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(unpinned),
        Err(KucUnicodeColorGlyphEvidenceError::ColorEmojiUnpinned { .. })
    ));

    let mut no_vs16 = fixture_input();
    no_vs16.final_text = no_vs16.final_text.replace(STAR_TEXT, "⭐");
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(no_vs16),
        Err(KucUnicodeColorGlyphEvidenceError::RequiredGraphemeMissing { .. })
    ));

    let mut monochrome = fixture_input();
    monochrome.star_crop =
        KucRgbaCropEvidence::new(KucBounds::new(0, 0, 2, 2), vec![[100, 100, 100, 255]; 4]);
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(monochrome),
        Err(KucUnicodeColorGlyphEvidenceError::InvalidCrop { .. })
    ));

    let mut indistinguishable = fixture_input();
    indistinguishable.control_crop = indistinguishable.star_crop.clone();
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(indistinguishable),
        Err(KucUnicodeColorGlyphEvidenceError::IndistinguishableCrops)
    ));
}

#[test]
fn fixture_builder_rejects_missing_catalog_pin_material() {
    let mut missing_path = fixture_input();
    missing_path.face.source_file_path = None;
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(missing_path),
        Err(KucUnicodeColorGlyphEvidenceError::ColorEmojiUnpinned { .. })
    ));

    let mut missing_hash = fixture_input();
    missing_hash.face.raw_file_sha256 = None;
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(missing_hash),
        Err(KucUnicodeColorGlyphEvidenceError::ColorEmojiUnpinned { .. })
    ));
}

#[test]
fn fixture_builder_rejects_changed_ime_scalar_sequences() {
    let mut changed_preedit = fixture_input();
    changed_preedit.ime.preedit_scalars = vec![0x41];
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(changed_preedit),
        Err(KucUnicodeColorGlyphEvidenceError::ExpectedScalarSequenceChanged { target, .. })
            if target == IME_PREEDIT_TEXT
    ));

    let mut changed_commit = fixture_input();
    changed_commit.ime.commit_scalars = vec![0x42];
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(changed_commit),
        Err(KucUnicodeColorGlyphEvidenceError::ExpectedScalarSequenceChanged { target, .. })
            if target == IME_COMMIT_TEXT
    ));
}

#[test]
fn fixture_builder_rejects_any_missing_evidence_hash() {
    let mut no_accesskit_snapshot = fixture_input();
    no_accesskit_snapshot.accesskit_text_snapshot_hash.clear();
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(no_accesskit_snapshot),
        Err(KucUnicodeColorGlyphEvidenceError::EmptyEvidenceHash { field })
            if field == "accesskit_text_snapshot_hash"
    ));

    let mut no_frame_hash = fixture_input();
    no_frame_hash.root_frame_hash.clear();
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(no_frame_hash),
        Err(KucUnicodeColorGlyphEvidenceError::EmptyEvidenceHash { field }) if field == "root_frame_hash"
    ));

    let mut no_record_hash = fixture_input();
    no_record_hash.root_record_hash.clear();
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(no_record_hash),
        Err(KucUnicodeColorGlyphEvidenceError::EmptyEvidenceHash { field }) if field == "root_record_hash"
    ));

    let mut no_rgba_hash = fixture_input();
    no_rgba_hash.root_rgba_hash.clear();
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(no_rgba_hash),
        Err(KucUnicodeColorGlyphEvidenceError::EmptyEvidenceHash { field }) if field == "root_rgba_hash"
    ));
}

#[test]
fn current_platform_trace_is_typed_unavailable_or_runs_actual_pinned_root() {
    let mut options = KucUnicodeColorGlyphEvidenceOptions::default();
    let policy = options.config.catalog_policy();
    let Some(candidate) = policy.emoji_candidates.first() else {
        assert!(matches!(
            KucUnicodeColorGlyphEvidenceCapture::capture(options),
            Err(KucUnicodeColorGlyphEvidenceError::ColorEmojiUnavailable { .. })
        ));
        return;
    };
    let Ok(bytes) = std::fs::read(&candidate.source_file_path) else {
        assert!(matches!(
            KucUnicodeColorGlyphEvidenceCapture::capture(options),
            Err(KucUnicodeColorGlyphEvidenceError::ColorEmojiUnavailable { .. })
        ));
        return;
    };
    options.config = options
        .config
        .with_emoji_candidate_sha256([PlatformFontSha256::digest(&bytes)]);
    match KucUnicodeColorGlyphEvidenceCapture::capture(options) {
        Ok(evidence) => {
            assert_eq!(
                evidence.profile.profile_id,
                PlatformFontProfile::current().as_str()
            );
            assert!(evidence.chromatic_pixel_delta > 0);
        }
        Err(KucUnicodeColorGlyphEvidenceError::ColorEmojiUnavailable { .. }) => {
            panic!("a present current-platform color face was reported unavailable")
        }
        Err(error) => panic!("current-platform evidence failed: {error}"),
    }
}
