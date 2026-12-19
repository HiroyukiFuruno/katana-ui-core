#![cfg(feature = "egui")]

use katana_ui_core::egui::text_command_surface::{
    CONTROL_STAR_TEXT, IME_COMMIT_TEXT, IME_PREEDIT_TEXT, KucAccessKitNodeObservation, KucBounds,
    KucCaretObservation, KucHitTestObservation, KucImeTraceEvidence, KucRgbaCropEvidence,
    KucUnicodeColorGlyphEvidenceBuilder, KucUnicodeColorGlyphEvidenceCapture,
    KucUnicodeColorGlyphEvidenceError, KucUnicodeColorGlyphEvidenceInput,
    KucUnicodeColorGlyphEvidenceOptions, STAR_TEXT, ZWJ_TEXT,
};

use katana_ui_core::render_model::UiRect;

use katana_ui_core::text_raster::{
    PlatformColorEmojiAvailability, PlatformColorEmojiError, PlatformColorEmojiFaceRecord,
    PlatformColorEmojiUnavailableReason, PlatformEmojiFontCandidate, PlatformFontCatalog,
    PlatformFontCatalogPolicy, PlatformFontProfile, PlatformFontSha256, PlatformTextGraphemeRange,
};

use std::path::PathBuf;

const FIXTURE_TEXT: &str = "日本語 ⭐️ ☆ 👩‍💻";

#[test]
fn current_platform_capture_runs_actual_pinned_root_when_a_compatible_candidate_exists() {
    let mut options = KucUnicodeColorGlyphEvidenceOptions::default();
    let policy = options.config.catalog_policy();

    let mut configured = None;
    for candidate in policy.emoji_candidates {
        let Ok(bytes) = std::fs::read(&candidate.source_file_path) else {
            continue;
        };
        let hash = PlatformFontSha256::digest(&bytes);
        let mut config = options.config.clone();
        config.emoji_candidates = vec![candidate.source_file_path.clone()];
        config.emoji_candidate_sha256 = vec![hash];

        let candidate_catalog = PlatformFontCatalog::new(config.catalog_policy());
        if candidate_catalog.emoji_face().is_available() {
            configured = Some(config);
            break;
        }
    }

    if let Some(config) = configured {
        options.config = config;
        let evidence = KucUnicodeColorGlyphEvidenceCapture::capture(options)
            .expect("found a resolved local emoji candidate");
        assert_eq!(
            evidence.profile.profile_id,
            PlatformFontProfile::current().as_str()
        );
        assert!(evidence.chromatic_pixel_delta > 0);
        assert!(!evidence.accesskit_text_input.value.is_empty());
    }
}

#[test]
fn current_profile_capture_is_fail_closed_when_face_hash_is_wrong() {
    let mut options = KucUnicodeColorGlyphEvidenceOptions::default();
    let catalog_policy = options.config.catalog_policy();
    if catalog_policy.emoji_candidates.is_empty() {
        assert!(matches!(
            KucUnicodeColorGlyphEvidenceCapture::capture(options),
            Err(KucUnicodeColorGlyphEvidenceError::ColorEmojiUnavailable { .. })
        ));
        return;
    }
    options.config = options
        .config
        .with_emoji_candidate_sha256([PlatformFontSha256::digest(b"wrong emoji hash")]);
    let error = KucUnicodeColorGlyphEvidenceCapture::capture(options)
        .expect_err("pinned hash mismatch must fail");
    assert!(matches!(
        error,
        KucUnicodeColorGlyphEvidenceError::ColorEmojiUnpinned { .. }
            | KucUnicodeColorGlyphEvidenceError::ColorEmojiUnavailable { .. }
            | KucUnicodeColorGlyphEvidenceError::ColorEmojiFaceError { .. }
    ));
}

#[test]
fn unicode_error_display_uses_debug_fallback_without_panic() {
    let error = KucUnicodeColorGlyphEvidenceError::RootTrace("coverage".to_string());
    let rendered = format!("{error}");
    assert!(rendered.contains("RootTrace"));
    let another = KucUnicodeColorGlyphEvidenceError::InvalidAccessKitNode {
        reason: "node bounds are missing",
    };
    let rendered = format!("{another}");
    assert!(rendered.contains("InvalidAccessKitNode"));
}

#[path = "egui_unicode_color_glyph_evidence_contract/fixture_builder_rejects.rs"]
mod fixture_builder_rejects;
use fixture_builder_rejects::fixture_input;

#[path = "egui_unicode_color_glyph_evidence_contract/builder_fixture_rejects.rs"]
mod builder_fixture_rejects;
