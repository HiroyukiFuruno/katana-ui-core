use crate::egui::{FullRootArtifact, OpaqueMotionReceiptSequence};

use image::codecs::gif::GifEncoder;

use image::{Delay, Frame, GenericImageView, ImageDecoder, RgbaImage};

use sha2::{Digest, Sha256};

use std::collections::BTreeSet;

use std::path::Path;

use super::constants::{
    DEFAULT_ENCODER, DEFAULT_GIF_FILENAME, DEFAULT_MANIFEST_FILENAME, DEFAULT_MP4_FILENAME,
    DEFAULT_MUXER, GIF_DELAY_DENOMINATOR_MS, MOTION_SCHEMA,
};

use super::error::MotionArtifactError;

use super::ffmpeg::Ffmpeg;

use super::types::{
    MotionArtifact, MotionArtifactManifest, MotionArtifactSettings, MotionArtifactWriter,
};

use super::validation::{
    expected_stage_name, hash_sha256, io_error, validate_provenance, validate_settings,
};

struct LoadedFullRootFrames {
    images: Vec<RgbaImage>,
    root_hashes: Vec<String>,
    frame_sequence_sha256: String,
}

#[cfg(test)]
#[path = "process/tests.rs"]
mod tests;

#[path = "process/full_root_write.rs"]
mod full_root_write;
use full_root_write::{
    decode_full_root_frame, verify_decoded_full_root_evidence, write_full_root_manifest,
};
pub(super) use full_root_write::{json_error, write_gif};

#[path = "process/full_root_load.rs"]
mod full_root_load;
