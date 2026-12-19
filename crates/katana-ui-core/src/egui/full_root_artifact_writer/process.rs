use super::metadata::{FrameRootMetadata, FullRootArtifact, FullRootArtifactError};
use super::validation::{
    checked_rgba_len, encode_png, sha256_hex, validate_output_dir, validate_stage_id,
};
use crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame;
use std::fs;
use std::path::Path;

/// KUC-owned encoder for one already-composited root frame.
#[derive(Debug, Default, Clone, Copy)]
pub struct FullRootArtifactWriter;

impl FullRootArtifactWriter {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Writes one root PNG and a metadata-only manifest.
    pub fn write(
        &self,
        frame: &EguiTextCommandSurfaceHostRootFrame,
        output_dir: &Path,
        stage_id: &str,
    ) -> Result<FullRootArtifact, FullRootArtifactError> {
        validate_output_dir(output_dir)?;
        validate_stage_id(stage_id)?;

        let (rgba, width, height, expected_pixel_hash) = frame.artifact_rgba();
        let pixel_hash = validate_frame_pixels(rgba, width, height, expected_pixel_hash)?;

        fs::create_dir_all(output_dir).map_err(FullRootArtifactError::CreateDirectory)?;
        let png_path = output_dir.join(format!("{stage_id}.png"));
        let manifest_path = output_dir.join(format!("{stage_id}.manifest.json"));
        let png_bytes = encode_png(rgba, width, height)?;
        fs::write(&png_path, &png_bytes).map_err(|source| FullRootArtifactError::Write {
            path: png_path.clone(),
            source,
        })?;

        let png_sha256 = sha256_hex(&png_bytes);
        let metadata = FrameRootMetadata {
            stage_id,
            png_path: png_path.clone(),
            manifest_path: manifest_path.clone(),
            width,
            height,
            root_record_hash: frame.record().record_hash(),
            pixel_hash: pixel_hash.clone(),
        };
        let manifest = metadata.manifest(&png_sha256);
        let manifest_bytes =
            serde_json::to_vec_pretty(&manifest).map_err(FullRootArtifactError::ManifestEncode)?;
        fs::write(&manifest_path, manifest_bytes).map_err(|source| {
            FullRootArtifactError::Write {
                path: manifest_path.clone(),
                source,
            }
        })?;

        Ok(FullRootArtifact::from_metadata(metadata, png_sha256))
    }
}

fn validate_frame_pixels(
    rgba: &[u8],
    width: u32,
    height: u32,
    expected_pixel_hash: &str,
) -> Result<String, FullRootArtifactError> {
    let expected_len = checked_rgba_len(width, height)?;
    if rgba.len() != expected_len {
        return Err(FullRootArtifactError::RgbaLength {
            expected: expected_len,
            actual: rgba.len(),
        });
    }
    if rgba.iter().all(|byte| *byte == 0) {
        return Err(FullRootArtifactError::EmptyPixels);
    }
    let pixel_hash = sha256_hex(rgba);
    if pixel_hash != expected_pixel_hash {
        return Err(FullRootArtifactError::FrameHashMismatch);
    }
    Ok(pixel_hash)
}

#[cfg(test)]
#[path = "process/process_tests.rs"]
mod tests;
