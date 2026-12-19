use super::support::json_bytes;
use super::{
    ConsumerArtifactLeafId, ConsumerArtifactPlanError, ConsumerArtifactPlanExecutionError,
};
use crate::egui::text_command_surface::{
    KucUnicodeColorGlyphEvidenceCapture, KucUnicodeColorGlyphEvidenceOptions,
};
use crate::text_raster::PlatformFontSha256;
use sha2::{Digest, Sha256};

const STAGE_UNICODE_EVIDENCE_DOMAIN: &[u8] = b"kuc.consumer-artifact.unicode-evidence.v1";

pub(super) fn capture_unicode_evidence_typed(
    options: KucUnicodeColorGlyphEvidenceOptions,
) -> Result<Vec<u8>, ConsumerArtifactPlanExecutionError> {
    let unicode = KucUnicodeColorGlyphEvidenceCapture::capture(options)
        .map_err(ConsumerArtifactPlanExecutionError::UnicodeEvidence)?;
    let mut published = unicode_evidence_value(unicode)?;
    remove_catalog_face_source_path(&mut published)?;
    Ok(json_bytes(&published)?)
}

fn unicode_evidence_value<T: serde::Serialize>(
    unicode: T,
) -> Result<serde_json::Value, ConsumerArtifactPlanError> {
    serde_json::to_value(unicode)
        .map_err(|error| ConsumerArtifactPlanError::UnicodeEvidence(error.to_string()))
}

fn remove_catalog_face_source_path(
    published: &mut serde_json::Value,
) -> Result<(), ConsumerArtifactPlanError> {
    let catalog_face = published
        .get_mut("catalog_face")
        .and_then(serde_json::Value::as_object_mut)
        .ok_or_else(|| {
            ConsumerArtifactPlanError::UnicodeEvidence(
                "Unicode evidence catalog face is missing".to_owned(),
            )
        })?;
    if catalog_face.remove("source_file_path").is_none() {
        return Err(ConsumerArtifactPlanError::UnicodeEvidence(
            "Unicode evidence catalog face source path is missing".to_owned(),
        ));
    }
    Ok(())
}

pub(super) fn artifact_unicode_evidence_options() -> KucUnicodeColorGlyphEvidenceOptions {
    let mut options = KucUnicodeColorGlyphEvidenceOptions::default();
    pin_first_readable_emoji_candidate(&mut options.config);
    options
}

fn pin_first_readable_emoji_candidate(config: &mut crate::text_raster::PlatformTextRasterConfig) {
    let has_matching_declared_pin = config
        .emoji_candidates
        .iter()
        .zip(&config.emoji_candidate_sha256)
        .any(|(path, expected)| {
            std::fs::read(path)
                .ok()
                .is_some_and(|bytes| PlatformFontSha256::digest(&bytes) == *expected)
        });
    if has_matching_declared_pin {
        return;
    }
    let Some((path, hash)) = config.emoji_candidates.iter().find_map(|path| {
        std::fs::read(path)
            .ok()
            .map(|bytes| (path.clone(), PlatformFontSha256::digest(&bytes)))
    }) else {
        return;
    };
    /* WHY: consumer artifactはhost固有のfont policyを注入しないため、KUCが読み込めた候補だけをpinする。既知のrelease pinに一致しないNoto buildでも、読み込んだ実体を同じ実行内で検証する。 */
    config.emoji_candidates = vec![path];
    config.emoji_candidate_sha256 = vec![hash];
}

pub(super) fn bind_unicode_evidence(
    unicode_evidence: &[u8],
    stage_id: &str,
    leaf: &ConsumerArtifactLeafId,
    root_revision: u64,
    root_record_hash: &str,
    accesskit_snapshot_hash: &str,
    receipt_fingerprint: &str,
) -> String {
    let mut hasher = Sha256::new();
    for field in [
        STAGE_UNICODE_EVIDENCE_DOMAIN,
        unicode_evidence,
        stage_id.as_bytes(),
        leaf.as_str().as_bytes(),
        &root_revision.to_be_bytes(),
        root_record_hash.as_bytes(),
        accesskit_snapshot_hash.as_bytes(),
        receipt_fingerprint.as_bytes(),
    ] {
        hasher.update((field.len() as u64).to_be_bytes());
        hasher.update(field);
    }
    hex::encode(hasher.finalize())
}

#[cfg(test)]
#[path = "unicode_evidence/tests.rs"]
mod tests;
