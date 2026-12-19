use super::*;

use crate::text_raster::catalog::{PlatformRegularFontFace, PlatformRegularFontFaces};

use crate::text_raster::{
    PlatformColorEmojiAvailability, PlatformColorEmojiUnavailableReason,
    PlatformFontCatalogFingerprint, PlatformFontProfile,
};

use cosmic_text::{Stretch, Style as FontStyle, Weight};

use std::path::PathBuf;

const TEST_FONT_SIZE_PX: f32 = 16.0;

const TEST_FACE_INDEX: u32 = 3;

const TEST_FACE_WEIGHT: u16 = 300;

const TEST_MONOSPACE_FACE_WEIGHT: u16 = 650;

fn selected_non_regular_faces() -> ResolvedTextFaces {
    let proportional = PlatformRegularFontFace {
        family: "Candidate".to_owned(),
        source_file_path: PathBuf::from("candidate.ttc"),
        index: TEST_FACE_INDEX,
        weight: TEST_FACE_WEIGHT,
        style: FontStyle::Oblique,
        stretch: Stretch::Condensed,
        selection_family: "__candidate__".to_owned(),
    };
    let monospace = PlatformRegularFontFace {
        selection_family: "__monospace__".to_owned(),
        ..proportional.clone()
    };
    ResolvedTextFaces::from_candidate_faces(PlatformRegularFontFaces {
        proportional: vec![proportional],
        monospace: vec![monospace],
    })
}

fn selected_distinct_regular_and_monospace_faces() -> ResolvedTextFaces {
    let proportional = PlatformRegularFontFace {
        family: "Candidate".to_owned(),
        source_file_path: PathBuf::from("candidate.ttc"),
        index: TEST_FACE_INDEX,
        weight: TEST_FACE_WEIGHT,
        style: FontStyle::Oblique,
        stretch: Stretch::Condensed,
        selection_family: "__candidate__".to_owned(),
    };
    let monospace = PlatformRegularFontFace {
        family: "Monospace".to_owned(),
        source_file_path: PathBuf::from("monospace.ttc"),
        index: TEST_FACE_INDEX,
        weight: TEST_MONOSPACE_FACE_WEIGHT,
        style: FontStyle::Italic,
        stretch: Stretch::Expanded,
        selection_family: "__monospace__".to_owned(),
    };
    ResolvedTextFaces::from_candidate_faces(PlatformRegularFontFaces {
        proportional: vec![proportional],
        monospace: vec![monospace],
    })
}

#[test]
fn selected_candidate_face_keeps_its_attrs_for_all_latin_style_requests() {
    let face = PlatformColorEmojiFaceRecord {
        platform_profile: PlatformFontProfile::Unsupported,
        family_identity: String::new(),
        source_file_path: None,
        raw_file_sha256: None,
        catalog_fingerprint: PlatformFontCatalogFingerprint::from_bytes([0; 32]),
        availability: PlatformColorEmojiAvailability::Unavailable(
            PlatformColorEmojiUnavailableReason::NoCandidates,
        ),
    };
    let faces = selected_non_regular_faces();
    for (bold, italic, token_weight, monospace) in [
        (false, false, 300, false),
        (true, false, 700, false),
        (false, true, 650, false),
        (false, false, 900, true),
    ] {
        let mut token = font();
        token.weight = token_weight;
        let mut span = UiTextSpan::plain("Latin");
        span.style.bold = bold;
        span.style.italic = italic;
        span.style.monospace = monospace;
        let attrs = attrs_for_span(&token, &span, [u8::MAX; RGBA_CHANNEL_COUNT], &face, &faces)
            .expect("candidate attrs");
        assert_eq!(attrs.family, cosmic_text::Family::Name("__monospace__"));
        assert_eq!(attrs.weight, Weight(300));
        assert_eq!(attrs.style, FontStyle::Oblique);
        assert_eq!(attrs.stretch, Stretch::Condensed);
    }
}

#[test]
fn non_ascii_monospace_span_uses_proportional_fallback_face_attrs() {
    let face = PlatformColorEmojiFaceRecord {
        platform_profile: PlatformFontProfile::Unsupported,
        family_identity: String::new(),
        source_file_path: None,
        raw_file_sha256: None,
        catalog_fingerprint: PlatformFontCatalogFingerprint::from_bytes([0; 32]),
        availability: PlatformColorEmojiAvailability::Unavailable(
            PlatformColorEmojiUnavailableReason::NoCandidates,
        ),
    };
    let faces = selected_distinct_regular_and_monospace_faces();

    for text in ["ASCII", "日本語", "a日本"] {
        let mut span = UiTextSpan::plain(text);
        span.style.monospace = true;
        let attrs = attrs_for_span(&font(), &span, [u8::MAX; RGBA_CHANNEL_COUNT], &face, &faces)
            .expect("monospace candidate attrs");

        assert_eq!(
            attrs.family,
            if text.is_ascii() {
                cosmic_text::Family::Name("__monospace__")
            } else {
                cosmic_text::Family::Name("__candidate__")
            },
        );
        if text.is_ascii() {
            assert_eq!(attrs.weight, Weight(650));
            assert_eq!(attrs.style, FontStyle::Italic);
            assert_eq!(attrs.stretch, Stretch::Expanded);
        } else {
            assert_eq!(attrs.weight, Weight(TEST_FACE_WEIGHT));
            assert_eq!(attrs.style, FontStyle::Oblique);
            assert_eq!(attrs.stretch, Stretch::Condensed);
        }
    }
}

#[path = "attributes_tests/generic_emoji_candidate.rs"]
mod generic_emoji_candidate;
use generic_emoji_candidate::font;
