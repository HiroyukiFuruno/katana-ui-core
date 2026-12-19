use super::*;

impl crate::text_raster::catalog_types::PlatformEmojiFontLoader for FakeLoader {
    fn load(
        &mut self,
        _candidate: &crate::text_raster::catalog_types::PlatformEmojiFontCandidate,
    ) -> Result<
        crate::text_raster::catalog_types::PlatformEmojiFontObservation,
        crate::text_raster::catalog_types::PlatformEmojiFontLoadError,
    > {
        self.result.clone()
    }
}

pub(super) fn candidate(
    profile: PlatformFontProfile,
) -> crate::text_raster::catalog_types::PlatformEmojiFontCandidate {
    PlatformFontCatalogPolicy::for_profile(profile).emoji_candidates[0].clone()
}

pub(super) fn observation(
    candidate: &crate::text_raster::catalog_types::PlatformEmojiFontCandidate,
    family: &str,
) -> crate::text_raster::catalog_types::PlatformEmojiFontObservation {
    crate::text_raster::catalog_types::PlatformEmojiFontObservation {
        actual_family: family.to_string(),
        source_file_path: candidate.source_file_path.clone(),
        raw_file_sha256: PlatformFontSha256::digest(b"synthetic font bytes"),
    }
}

#[test]
fn profile_policies_select_required_color_emoji_candidates() {
    let cases = [
        (
            PlatformFontProfile::MacOs,
            "Apple Color Emoji",
            "Apple Color Emoji.ttc",
        ),
        (
            PlatformFontProfile::Windows,
            "Segoe UI Emoji",
            "seguiemj.ttf",
        ),
        (
            PlatformFontProfile::Linux,
            "Noto Color Emoji",
            "NotoColorEmoji.ttf",
        ),
    ];
    for (profile, family, file_name) in cases {
        let policy = PlatformFontCatalogPolicy::for_profile(profile);
        let selected = &policy.emoji_candidates[0];
        assert_eq!(family, selected.expected_family);
        assert!(
            selected
                .source_file_path
                .to_string_lossy()
                .ends_with(file_name)
        );
    }
}

#[test]
fn resolved_record_contains_face_identity_hash_and_fingerprint() {
    let mut policy = PlatformFontCatalogPolicy::new(
        PlatformFontProfile::Linux,
        Vec::new(),
        Vec::new(),
        vec![candidate(PlatformFontProfile::Linux)],
    );
    let expected_hash = PlatformFontSha256::digest(b"synthetic font bytes");
    policy.emoji_candidates[0].expected_raw_file_sha256 = Some(expected_hash);
    let selected = policy.emoji_candidates[0].clone();
    let mut loader = FakeLoader {
        result: Ok(observation(&selected, "Noto Color Emoji")),
    };
    let record = PlatformColorEmojiFaceResolver::resolve(&policy, &mut loader);

    assert!(record.is_available());
    assert_eq!(record.family_identity, "Noto Color Emoji");
    assert_eq!(record.source_file_path, Some(selected.source_file_path));
    assert_eq!(record.raw_file_sha256, Some(expected_hash));
    assert_eq!(record.catalog_fingerprint, policy.fingerprint());
}

#[test]
fn missing_face_is_typed_unavailable() {
    let policy = PlatformFontCatalogPolicy::for_profile(PlatformFontProfile::MacOs);
    let path = policy.emoji_candidates[0].source_file_path.clone();
    let mut loader = FakeLoader {
        result: Err(PlatformEmojiFontLoadError::Missing {
            source_file_path: path.clone(),
        }),
    };
    let record = PlatformColorEmojiFaceResolver::resolve(&policy, &mut loader);

    assert!(matches!(
        record.availability,
        PlatformColorEmojiAvailability::Unavailable(
            PlatformColorEmojiUnavailableReason::MissingCandidates { .. }
        )
    ));
    assert_eq!(record.source_file_path, None);
}

#[test]
fn no_emoji_candidate_is_typed_unavailable() {
    let policy = PlatformFontCatalogPolicy::new(
        PlatformFontProfile::MacOs,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    let mut loader = FakeLoader {
        result: Err(PlatformEmojiFontLoadError::Io {
            source_file_path: std::path::PathBuf::from("/unused-font.ttf"),
            message: "unused".to_string(),
        }),
    };
    let record = PlatformColorEmojiFaceResolver::resolve(&policy, &mut loader);

    assert!(matches!(
        record.availability,
        PlatformColorEmojiAvailability::Unavailable(
            PlatformColorEmojiUnavailableReason::NoCandidates
        )
    ));
}

#[test]
fn candidate_load_error_is_typed() {
    let policy = PlatformFontCatalogPolicy::for_profile(PlatformFontProfile::Windows);
    let source_file_path = policy.emoji_candidates[0].source_file_path.clone();
    let mut loader = FakeLoader {
        result: Err(PlatformEmojiFontLoadError::Io {
            source_file_path: source_file_path.clone(),
            message: "load failed".to_string(),
        }),
    };
    let record = PlatformColorEmojiFaceResolver::resolve(&policy, &mut loader);

    assert!(matches!(
        record.availability,
        PlatformColorEmojiAvailability::Error(PlatformColorEmojiError::CandidateLoad {
            source_file_path,
            error: PlatformEmojiFontLoadError::Io {
                source_file_path: source_file_path_again,
                message,
            },
        }) if source_file_path_again == source_file_path && message == "load failed"
    ));
}
