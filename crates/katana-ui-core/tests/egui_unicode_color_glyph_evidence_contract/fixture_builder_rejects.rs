use super::*;

pub(super) fn fixture_input() -> KucUnicodeColorGlyphEvidenceInput {
    let path = PathBuf::from("kuc-fixture-color-emoji.ttf");
    let font_hash = PlatformFontSha256::digest(b"kuc fixture color face");
    let policy = PlatformFontCatalogPolicy::new(
        PlatformFontProfile::Linux,
        Vec::new(),
        Vec::new(),
        vec![
            PlatformEmojiFontCandidate::new(path.clone(), "Noto Color Emoji")
                .with_expected_raw_file_sha256(font_hash),
        ],
    );
    let face = PlatformColorEmojiFaceRecord {
        platform_profile: PlatformFontProfile::Linux,
        family_identity: "Noto Color Emoji".to_string(),
        source_file_path: Some(path),
        raw_file_sha256: Some(font_hash),
        catalog_fingerprint: policy.fingerprint(),
        availability: PlatformColorEmojiAvailability::Resolved,
    };
    let ranges = PlatformTextGraphemeRange::ranges(FIXTURE_TEXT);
    let range_for = |target: &str| {
        ranges
            .iter()
            .find(|range| FIXTURE_TEXT.get(range.byte_start..range.byte_end) == Some(target))
            .map(|range| (range.byte_start, range.byte_end))
            .unwrap_or((0, 0))
    };
    KucUnicodeColorGlyphEvidenceInput {
        profile: PlatformFontProfile::Linux,
        catalog_policy: policy,
        face,
        final_text: FIXTURE_TEXT.to_string(),
        ime: KucImeTraceEvidence {
            preedit_scalars: IME_PREEDIT_TEXT.chars().map(u32::from).collect(),
            commit_scalars: IME_COMMIT_TEXT.chars().map(u32::from).collect(),
            preedit_event_seen: true,
            commit_event_seen: true,
        },
        caret: KucCaretObservation::from_ui_rect(UiRect::new(0, 0, 2, 16)),
        hit_tests: [
            ("star", STAR_TEXT),
            ("control_star", CONTROL_STAR_TEXT),
            ("zwj", ZWJ_TEXT),
        ]
        .into_iter()
        .map(|(target, value)| {
            let (byte_start, byte_end) = range_for(value);
            KucHitTestObservation {
                target: target.to_string(),
                query_x: 1,
                query_y: 1,
                byte_start,
                byte_end,
            }
        })
        .collect(),
        star_crop: KucRgbaCropEvidence::new(
            KucBounds::new(0, 0, 2, 2),
            vec![
                [255, 0, 0, 255],
                [0, 255, 0, 255],
                [0, 0, 255, 255],
                [255, 255, 0, 255],
            ],
        ),
        control_crop: KucRgbaCropEvidence::new(
            KucBounds::new(0, 0, 2, 2),
            vec![
                [80, 80, 80, 255],
                [120, 120, 120, 255],
                [160, 160, 160, 255],
                [200, 200, 200, 255],
            ],
        ),
        accesskit_text_input: Some(KucAccessKitNodeObservation {
            node_id: "fixture-text-input".to_string(),
            role: "MultilineTextInput".to_string(),
            value: FIXTURE_TEXT.to_string(),
            scalar_sequence: FIXTURE_TEXT.chars().map(u32::from).collect(),
            bounds: KucBounds::new(0, 0, 320, 120),
        }),
        accesskit_text_snapshot_hash: "accesskit-hash".to_string(),
        root_frame_hash: "root-frame-hash".to_string(),
        root_record_hash: "root-record-hash".to_string(),
        root_rgba_hash: "root-rgba-hash".to_string(),
    }
}

#[test]
fn fixture_builder_emits_stable_canonical_artifact_and_hash() -> Result<(), String> {
    let first = KucUnicodeColorGlyphEvidenceBuilder::build(fixture_input())
        .map_err(|error| error.to_string())?;
    let second = KucUnicodeColorGlyphEvidenceBuilder::build(fixture_input())
        .map_err(|error| error.to_string())?;
    assert_eq!(
        first.canonical_json().map_err(|error| error.to_string())?,
        second.canonical_json().map_err(|error| error.to_string())?
    );
    assert_eq!(first.artifact_sha256(), second.artifact_sha256());
    let canonical_json = first.canonical_json().map_err(|error| error.to_string())?;
    assert!(canonical_json.starts_with("{\"schema\":"));
    assert!(canonical_json.contains("\"artifact_sha256\":"));
    assert!(first.chromatic_pixel_delta > 0);
    Ok(())
}

#[test]
fn fixture_builder_rejects_profile_and_catalog_fingerprint_mismatch() {
    let mut profile_mismatch = fixture_input();
    profile_mismatch.profile = PlatformFontProfile::Windows;
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(profile_mismatch),
        Err(KucUnicodeColorGlyphEvidenceError::ProfileMismatch { .. })
    ));

    let mut fingerprint_mismatch = fixture_input();
    fingerprint_mismatch.face.catalog_fingerprint =
        katana_ui_core::text_raster::PlatformFontCatalogFingerprint::from_bytes([0xAB; 32]);
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(fingerprint_mismatch),
        Err(KucUnicodeColorGlyphEvidenceError::CatalogFingerprintMismatch { .. })
    ));
}

#[test]
fn fixture_builder_rejects_unavailable_color_emoji_face() {
    let mut unavailable_face = fixture_input();
    unavailable_face.face.availability = PlatformColorEmojiAvailability::Unavailable(
        PlatformColorEmojiUnavailableReason::MissingCandidates {
            source_file_paths: vec![PathBuf::from("missing-color-emoji.ttf")],
        },
    );
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(unavailable_face),
        Err(KucUnicodeColorGlyphEvidenceError::ColorEmojiUnavailable { .. })
    ));
}

#[test]
fn fixture_builder_rejects_font_error_as_fail_closed_path() {
    let mut face_error = fixture_input();
    face_error.face.availability =
        PlatformColorEmojiAvailability::Error(PlatformColorEmojiError::HashMismatch {
            source_file_path: PathBuf::from("mismatch.ttf"),
            expected: PlatformFontSha256::digest(b"expected"),
            actual: PlatformFontSha256::digest(b"actual"),
        });
    assert!(matches!(
        KucUnicodeColorGlyphEvidenceBuilder::build(face_error),
        Err(KucUnicodeColorGlyphEvidenceError::ColorEmojiFaceError { .. })
    ));
}
