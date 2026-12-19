use super::*;

use crate::egui::motion_artifact_writer::constants::VARIABLE_VIEWPORT_STAGING_DIRECTORY;

use crate::egui::motion_artifact_writer::fake_ffmpeg::{FakeFfmpegSpec, install};

use crate::egui::motion_artifact_writer::types::VariableViewportSourceViewport;

use crate::egui::opaque_motion_receipt::MotionFrameSemanticEvidence;

use crate::egui::text_command_surface::STAR_TEXT;

use crate::egui::text_command_surface::accesskit_projection::{
    AccessKitTextInputBounds, AccessKitTextInputNode, AccessKitTextInputRole,
};

use crate::egui::{FullRootArtifact, OpaqueRootArtifactReceipt};

#[cfg(unix)]
use cap_fs_ext::DirExt;

use image::{ColorType, ImageEncoder, Rgba, RgbaImage};

use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[cfg(unix)]
type ReceiptSnapshot = (std::path::PathBuf, Vec<u8>, std::path::PathBuf, Vec<u8>);

#[cfg(unix)]
#[derive(Clone, Copy)]
enum ReplacementKind {
    Regular,
    Hardlink,
    Symlink,
    DanglingSymlink,
}

#[cfg(unix)]
#[derive(Clone, Copy)]
enum OccupiedTargetKind {
    StagingSymlink,
    GifHardlink,
    Mp4Symlink,
    GifDanglingSymlink,
    ManifestHardlink,
}

struct PathEnvGuard(Option<std::ffi::OsString>);

#[path = "tests/assert_motion.rs"]
mod assert_motion;
use assert_motion::{
    assert_invalid_accesskit_node_shape, assert_real_motion_semantics,
    assert_semantic_serializer_rejects_non_string_keys, capture_resize_motion_sequence,
};

#[path = "tests/rejects_before_variable.rs"]
mod rejects_before_variable;

#[path = "tests/output_pinned_assert.rs"]
mod output_pinned_assert;
#[cfg(unix)]
use output_pinned_assert::{assert_receipt_snapshot_is_preserved, receipt_snapshot};

#[path = "tests/preserves_variable_viewport.rs"]
mod preserves_variable_viewport;

#[path = "tests/assert_invalid_accesskit.rs"]
mod assert_invalid_accesskit;
use assert_invalid_accesskit::{assert_invalid_semantic_cases, metadata_receipt_with_semantics};

#[path = "tests/public_staging_pinned.rs"]
mod public_staging_pinned;
#[cfg(unix)]
use public_staging_pinned::replace_pinned_file;

#[path = "tests/variable_viewport_env.rs"]
mod variable_viewport_env;

#[path = "tests/receipt_valid_rejects.rs"]
mod receipt_valid_rejects;
use receipt_valid_rejects::{valid_accesskit_text_input_node, valid_motion_semantics};

#[path = "tests/public_staging_claim.rs"]
mod public_staging_claim;

#[path = "tests/output_late_pinned.rs"]
mod output_late_pinned;

#[path = "tests/variable.rs"]
mod variable;
use variable::{assert_missing_and_unrelated_semantics, receipt, variable_sequence};

#[path = "tests/variable_viewport_writer.rs"]
mod variable_viewport_writer;

#[path = "tests/encoder_staging_writer.rs"]
mod encoder_staging_writer;
use encoder_staging_writer::{metadata_receipt, temp_dir};
