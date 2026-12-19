use std::path::{Path, PathBuf};

use std::process::Output;

use super::constants::{
    DEFAULT_ENCODER, DEFAULT_MUXER, DEFAULT_PIXEL_FORMAT, ROOT_IMAGE_PATTERN,
    STAGE_DIMENSIONS_PREFIX,
};

use super::error::MotionArtifactError;

use super::types::MotionArtifactSettings;

use crate::egui::system::ProcessService;

const FRAME_MD5_HEX_LENGTH: usize = 32;

#[derive(Debug)]
pub(super) struct Ffmpeg {
    pub path: PathBuf,
    pub version: String,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct FrameEvidence {
    pub frame_hashes: Vec<String>,
    pub width: u32,
    pub height: u32,
}

#[cfg(test)]
#[path = "ffmpeg/tests.rs"]
mod tests;

#[path = "ffmpeg/evidence_framemd5_parse.rs"]
mod evidence_framemd5_parse;
#[cfg(test)]
use evidence_framemd5_parse::{parse_framemd5_dimensions, parse_framemd5_hash};

#[path = "ffmpeg/discover_executable.rs"]
mod discover_executable;
use discover_executable::process_detail;
#[cfg(test)]
use discover_executable::{discover_version, executable_names, find_executable};
