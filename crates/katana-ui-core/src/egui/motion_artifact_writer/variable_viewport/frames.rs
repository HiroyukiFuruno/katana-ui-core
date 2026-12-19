use crate::egui::OpaqueRootArtifactReceipt;

use image::{Rgba, RgbaImage};

use sha2::{Digest, Sha256};

use std::collections::BTreeSet;

use std::io::{Read, Write};

use std::path::Path;

use super::super::error::MotionArtifactError;

use super::super::types::VariableViewportSourceViewport;

use super::super::validation::{
    expected_stage_name, hash_sha256, io_error, validate_provenance_bytes,
};

use super::frames_decode::decode_receipt_png;

const RGBA_CHANNEL_COUNT: u64 = 4;

const NORMALIZED_FRAME_COPY_COUNT: u64 = 2;

const MAX_VARIABLE_VIEWPORT_WORKING_SET_BYTES: u64 = 1024 * 1024 * 1024;

pub(super) const MAX_VARIABLE_VIEWPORT_ENCODED_PNG_BYTES: u64 =
    MAX_VARIABLE_VIEWPORT_WORKING_SET_BYTES / 16;

pub(super) const MAX_VARIABLE_VIEWPORT_PROVENANCE_BYTES: u64 = 1024 * 1024;

const BOUNDED_READ_CHUNK_BYTES: usize = 64 * 1024;

pub(super) type StagingFrameEncoder =
    dyn FnMut(&RgbaImage, &Path, &mut dyn Write) -> Result<(), MotionArtifactError>;

pub(super) struct LoadedReceipts {
    pub(super) images: Vec<RgbaImage>,
    pub(super) source_viewports: Vec<VariableViewportSourceViewport>,
    pub(super) source_png_sha256: Vec<String>,
    pub(super) root_record_hashes: Vec<String>,
    pub(super) frame_sequence_sha256: String,
}

pub(super) fn validate_normalized_working_set(
    receipts: &[OpaqueRootArtifactReceipt],
) -> Result<(), MotionArtifactError> {
    let width = receipts
        .iter()
        .map(|receipt| receipt.artifact().width())
        .max()
        .ok_or(MotionArtifactError::EmptySequence)?;
    let height = receipts
        .iter()
        .map(|receipt| receipt.artifact().height())
        .max()
        .ok_or(MotionArtifactError::EmptySequence)?;
    let source_bytes = receipts.iter().try_fold(0_u64, |total, receipt| {
        let bytes = rgba_bytes(receipt.artifact().width(), receipt.artifact().height())?;
        total
            .checked_add(bytes)
            .ok_or(MotionArtifactError::InvalidSettings)
    })?;
    let frame_count =
        u64::try_from(receipts.len()).map_err(|_| MotionArtifactError::InvalidSettings)?;
    let normalized_bytes = rgba_bytes(width, height)?
        .checked_mul(frame_count)
        .and_then(|bytes| bytes.checked_mul(NORMALIZED_FRAME_COPY_COUNT))
        .ok_or(MotionArtifactError::InvalidSettings)?;
    let working_set = source_bytes
        .checked_add(normalized_bytes)
        .ok_or(MotionArtifactError::InvalidSettings)?;
    if working_set > MAX_VARIABLE_VIEWPORT_WORKING_SET_BYTES {
        return Err(MotionArtifactError::InvalidSettings);
    }
    usize::try_from(working_set)
        .map(|_| ())
        .map_err(|_| MotionArtifactError::InvalidSettings)
}

pub(super) fn write_staging_frames(
    images: &[RgbaImage],
    staging_dir: &Path,
) -> Result<(), MotionArtifactError> {
    let mut encoder = encode_staging_frame;
    write_staging_frames_with_encoder(images, staging_dir, &mut encoder)
}

pub(super) fn write_staging_frames_with_encoder(
    images: &[RgbaImage],
    staging_dir: &Path,
    encoder: &mut StagingFrameEncoder,
) -> Result<(), MotionArtifactError> {
    for (index, image) in images.iter().enumerate() {
        let path = staging_dir
            .join(expected_stage_name(index))
            .with_extension("png");
        let mut bytes = Vec::new();
        encoder(image, &path, &mut bytes)?;
        std::fs::write(path, bytes).map_err(io_error)?;
    }
    Ok(())
}

pub(super) fn encode_staging_frame(
    image: &RgbaImage,
    path: &Path,
    writer: &mut dyn Write,
) -> Result<(), MotionArtifactError> {
    use image::ImageEncoder;

    if let Err(error) = image::codecs::png::PngEncoder::new(writer).write_image(
        image.as_raw(),
        image.width(),
        image.height(),
        image::ColorType::Rgba8.into(),
    ) {
        return Err(MotionArtifactError::InvalidPng {
            path: path.to_path_buf(),
            reason: error.to_string(),
        });
    }
    Ok(())
}

#[path = "frames/bytes_bounded_read.rs"]
mod bytes_bounded_read;
use bytes_bounded_read::rgba_bytes;
pub(super) use bytes_bounded_read::{load_receipts, normalize_frames};
#[cfg(test)]
pub(super) use bytes_bounded_read::{read_bounded, read_bounded_file};
