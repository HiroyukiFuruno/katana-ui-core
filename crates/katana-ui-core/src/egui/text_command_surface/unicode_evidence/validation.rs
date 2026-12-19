mod catalog;

mod crop;

mod grapheme;

mod serialization;

use super::constants::{
    CONTROL_STAR_TEXT, IME_COMMIT_TEXT, IME_PREEDIT_TEXT, STAR_TEXT, UNICODE_EVIDENCE_SCHEMA,
    UNICODE_EVIDENCE_SCHEMA_VERSION, ZWJ_TEXT,
};

use super::model::{
    KucCaretArtifact, KucRgbaCropArtifact, KucUnicodeColorGlyphEvidence,
    KucUnicodeColorGlyphEvidenceInput, KucUnicodeColorGlyphEvidenceProfileArtifact,
};

use super::types::KucUnicodeColorGlyphEvidenceError;

#[derive(Debug, Default, Clone, Copy)]
pub struct KucUnicodeColorGlyphEvidenceBuilder;

fn chromatic_pixel_delta(
    star: &KucRgbaCropArtifact,
    control_star: &KucRgbaCropArtifact,
) -> Result<i64, KucUnicodeColorGlyphEvidenceError> {
    if star == control_star {
        return Err(KucUnicodeColorGlyphEvidenceError::IndistinguishableCrops);
    }
    let delta = star
        .chromatic_pixel_count
        .saturating_sub(control_star.chromatic_pixel_count);
    if delta == 0 {
        return Err(KucUnicodeColorGlyphEvidenceError::IndistinguishableCrops);
    }
    i64::try_from(delta).map_err(|_| {
        KucUnicodeColorGlyphEvidenceError::Serialization(
            "chromatic pixel delta exceeds i64".to_string(),
        )
    })
}

fn validate_hashes(
    input: &KucUnicodeColorGlyphEvidenceInput,
) -> Result<(), KucUnicodeColorGlyphEvidenceError> {
    [
        (
            "accesskit_text_snapshot_hash",
            input.accesskit_text_snapshot_hash.as_str(),
        ),
        ("root_frame_hash", input.root_frame_hash.as_str()),
        ("root_record_hash", input.root_record_hash.as_str()),
        ("root_rgba_hash", input.root_rgba_hash.as_str()),
    ]
    .into_iter()
    .find_map(|(field, value)| value.is_empty().then_some(field))
    .map_or(Ok(()), |field| {
        Err(KucUnicodeColorGlyphEvidenceError::EmptyEvidenceHash { field })
    })
}

fn hit_test_artifact(hit: super::model::KucHitTestObservation) -> super::model::KucHitTestArtifact {
    super::model::KucHitTestArtifact {
        target: hit.target,
        query_x: hit.query_x,
        query_y: hit.query_y,
        byte_start: hit.byte_start,
        byte_end: hit.byte_end,
    }
}

#[cfg(test)]
#[path = "validation_tests.rs"]
mod tests;

#[path = "validation/validate_ime_artifact.rs"]
mod validate_ime_artifact;
#[cfg(test)]
use validate_ime_artifact::{validate_accesskit_node, validate_caret, validate_ime_events};
