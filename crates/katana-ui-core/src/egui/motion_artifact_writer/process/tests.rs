use super::*;

use crate::egui::motion_artifact_writer::MotionArtifactError;

use crate::egui::motion_artifact_writer::fake_ffmpeg::{FakeFfmpegSpec, install};

use crate::egui::{FullRootArtifact, OpaqueMotionReceiptSequence, OpaqueRootArtifactReceipt};

use image::ColorType;

use image::ImageEncoder;

use sha2::{Digest, Sha256};

use std::path::PathBuf;

use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_DIR_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct PathEnvGuard {
    saved: Option<std::ffi::OsString>,
}

#[path = "tests/guard_write_env.rs"]
mod guard_write_env;
use guard_write_env::with_fake_ffmpeg;

#[path = "tests/motion_receipt_png.rs"]
mod motion_receipt_png;
use motion_receipt_png::{receipt, tempfile_dir};
