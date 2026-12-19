use super::error::MotionArtifactError;
use super::types::MotionArtifactSettings;
use crate::egui::FullRootArtifact;
use sha2::{Digest, Sha256};

pub(super) fn validate_settings(
    settings: MotionArtifactSettings,
) -> Result<(), MotionArtifactError> {
    if settings.expected_frame_count == 0
        || settings.width == 0
        || settings.height == 0
        || settings.fps_numerator == 0
        || settings.fps_denominator == 0
    {
        Err(MotionArtifactError::InvalidSettings)
    } else {
        Ok(())
    }
}

pub(super) fn expected_stage_name(index: usize) -> String {
    format!(
        "{}{:0width$}",
        super::constants::STAGE_NAME_PREFIX,
        index,
        width = super::constants::STAGE_NAME_WIDTH
    )
}

pub(super) fn validate_provenance(receipt: &FullRootArtifact) -> Result<(), MotionArtifactError> {
    let manifest = std::fs::read(receipt.manifest_path()).map_err(io_error)?;
    validate_provenance_bytes(receipt, &manifest)
}

pub(super) fn validate_provenance_bytes(
    receipt: &FullRootArtifact,
    manifest: &[u8],
) -> Result<(), MotionArtifactError> {
    let value: serde_json::Value = match serde_json::from_slice(manifest) {
        Ok(value) => value,
        Err(error) => return Err(MotionArtifactError::Json(error.to_string())),
    };
    let object = value.as_object().ok_or(MotionArtifactError::Json(
        "root provenance is not an object".into(),
    ))?;
    let matches = object.get("width").and_then(serde_json::Value::as_u64)
        == Some(u64::from(receipt.width()))
        && object.get("height").and_then(serde_json::Value::as_u64)
            == Some(u64::from(receipt.height()))
        && object
            .get("root_record_hash")
            .and_then(serde_json::Value::as_str)
            == Some(receipt.root_record_hash())
        && object.get("pixel_hash").and_then(serde_json::Value::as_str)
            == Some(receipt.pixel_hash())
        && object.get("png_sha256").and_then(serde_json::Value::as_str)
            == Some(receipt.png_sha256());
    if matches {
        Ok(())
    } else {
        Err(MotionArtifactError::MissingProvenance(
            receipt.manifest_path().to_path_buf(),
        ))
    }
}

pub(super) fn hash_sha256(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub(super) fn io_error(error: std::io::Error) -> MotionArtifactError {
    MotionArtifactError::Io(error.to_string())
}

#[cfg(test)]
#[path = "validation/tests.rs"]
mod tests;
