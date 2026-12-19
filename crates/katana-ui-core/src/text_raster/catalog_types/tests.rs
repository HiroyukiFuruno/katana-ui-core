use super::*;

struct FakeLoader {
    result: Result<
        crate::text_raster::catalog_types::PlatformEmojiFontObservation,
        crate::text_raster::catalog_types::PlatformEmojiFontLoadError,
    >,
}

#[test]
fn wrong_hash_is_typed_error() {
    let mut policy = PlatformFontCatalogPolicy::for_profile(PlatformFontProfile::Windows);
    let expected = PlatformFontSha256::from_bytes([0; 32]);
    policy.emoji_candidates[0].expected_raw_file_sha256 = Some(expected);
    let selected = &policy.emoji_candidates[0];
    let mut loader = FakeLoader {
        result: Ok(observation(selected, "Segoe UI Emoji")),
    };
    let record = PlatformColorEmojiFaceResolver::resolve(&policy, &mut loader);

    assert!(matches!(
        record.availability,
        PlatformColorEmojiAvailability::Error(PlatformColorEmojiError::HashMismatch { .. })
    ));
}

#[test]
fn family_mismatch_is_typed_error() {
    let mut policy = PlatformFontCatalogPolicy::for_profile(PlatformFontProfile::Windows);
    let expected_hash = PlatformFontSha256::digest(b"synthetic font bytes");
    policy.emoji_candidates[0].expected_raw_file_sha256 = Some(expected_hash);
    let selected = policy.emoji_candidates[0].clone();
    let mut loader = FakeLoader {
        result: Ok(observation(&selected, "Wrong Family")),
    };
    let record = PlatformColorEmojiFaceResolver::resolve(&policy, &mut loader);

    assert!(matches!(
        record.availability,
        PlatformColorEmojiAvailability::Error(PlatformColorEmojiError::FamilyMismatch { .. })
    ));
}

#[test]
fn catalog_fingerprint_is_stable_for_equal_ordered_policy() {
    let first = PlatformFontCatalogPolicy::for_profile(PlatformFontProfile::MacOs);
    let second = PlatformFontCatalogPolicy::for_profile(PlatformFontProfile::MacOs);
    assert_eq!(first.fingerprint(), second.fingerprint());

    let mut reordered = first.clone();
    reordered.proportional_candidates.reverse();
    assert_ne!(first.fingerprint(), reordered.fingerprint());
}

#[test]
fn linux_release_emoji_candidates_are_pinned_and_resolve_the_matching_profile() {
    let policy = PlatformFontCatalogPolicy::for_profile(PlatformFontProfile::Linux);
    assert_eq!(policy.emoji_candidates.len(), 2);
    let candidate = &policy.emoji_candidates[1];
    let mut loader = FakeLoader {
        result: Ok(
            crate::text_raster::catalog_types::PlatformEmojiFontObservation {
                actual_family: "Noto Color Emoji".to_owned(),
                source_file_path: candidate.source_file_path.clone(),
                raw_file_sha256: candidate
                    .expected_raw_file_sha256
                    .expect("Linux release candidate is pinned"),
            },
        ),
    };
    let record = PlatformColorEmojiFaceResolver::resolve(&policy, &mut loader);

    assert!(record.is_available());
}

#[test]
fn unsupported_profile_is_typed_unavailable() {
    let policy = PlatformFontCatalogPolicy::new(
        PlatformFontProfile::Unsupported,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    let mut loader = FakeLoader {
        result: Err(PlatformEmojiFontLoadError::Missing {
            source_file_path: std::path::PathBuf::from("/unsupported-font.ttf"),
        }),
    };
    let record = PlatformColorEmojiFaceResolver::resolve(&policy, &mut loader);

    assert!(matches!(
        record.availability,
        PlatformColorEmojiAvailability::Unavailable(
            PlatformColorEmojiUnavailableReason::UnsupportedPlatformProfile
        )
    ));
}

#[path = "tests/candidate_typed_emoji.rs"]
mod candidate_typed_emoji;
use candidate_typed_emoji::observation;
