pub use super::error::FullRootArtifactError;

use super::{PAGE, ROOT_IDENTITY};

use katana_ui_core::egui::{
    FullRootArtifact, text_command_surface::EguiTextCommandSurfaceHostRootFrame,
};

use serde::Serialize;

use std::path::Path;

#[derive(Debug)]
pub(super) struct FullRootStep {
    pub(super) name: &'static str,
    pub(super) input: Vec<&'static str>,
    pub(super) evidence: RootEvidence,
    pub(super) frame: EguiTextCommandSurfaceHostRootFrame,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct RootEvidence {
    pub(super) identity: String,
    pub(super) state_revision: u64,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) rgba_sha256: String,
    pub(super) plan_sha256: String,
    pub(super) record_sha256: String,
    pub(super) accesskit_snapshot_sha256: String,
    pub(super) event_receipt: EventReceiptEvidence,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct EventReceiptEvidence {
    pub(super) root_identity: String,
    pub(super) state_revision: u64,
    pub(super) correlation_fingerprint: String,
    pub(super) event_batch_fingerprint: String,
    pub(super) consumed_once: bool,
    pub(super) event_cardinality: usize,
    pub(super) forwarder_calls: usize,
}

#[derive(Debug, Serialize)]
pub(super) struct FullRootManifest {
    pub(super) schema: &'static str,
    pub(super) schema_version: u32,
    pub(super) page: &'static str,
    pub(super) root_identity: &'static str,
    pub(super) execution: PlatformExecutionEvidence,
    pub(super) proof_scope: ProofScope,
    pub(super) frames: Vec<FullRootManifestFrame>,
    pub(super) gif_path: String,
    pub(super) gif_sha256: String,
    pub(super) mp4: Mp4ArtifactEvidence,
}

#[derive(Debug, Serialize)]
pub(super) struct Mp4ArtifactEvidence {
    pub(super) path: String,
    pub(super) sha256: String,
    pub(super) frame_sequence_sha256: String,
    pub(super) frame_count: usize,
    pub(super) fps: FrameRate,
    pub(super) container: &'static str,
    pub(super) codec: &'static str,
    pub(super) pixel_format: &'static str,
    pub(super) ffmpeg_path: String,
    pub(super) ffmpeg_version: String,
    pub(super) required_encoder: &'static str,
    pub(super) encoder_capability_verified: bool,
    pub(super) required_muxer: &'static str,
    pub(super) muxer_capability_verified: bool,
    pub(super) decoder: DecoderEvidence,
}

#[derive(Debug, Serialize)]
pub(super) struct FrameRate {
    pub(super) numerator: u32,
    pub(super) denominator: u32,
    pub(super) frames_per_second: f64,
}

#[derive(Debug, Serialize)]
pub(super) struct DecoderEvidence {
    pub(super) tool: String,
    pub(super) verified: bool,
    pub(super) decoded_frame_count: usize,
    pub(super) source_frame_hashes: Vec<String>,
    pub(super) decoded_frame_hashes: Vec<String>,
}

#[derive(Debug)]
pub(super) struct Mp4Artifact {
    pub(super) path: String,
    pub(super) sha256: String,
    pub(super) frame_sequence_sha256: String,
    pub(super) frame_count: usize,
    pub(super) fps: FrameRate,
    pub(super) container: &'static str,
    pub(super) codec: &'static str,
    pub(super) pixel_format: &'static str,
    pub(super) ffmpeg_path: String,
    pub(super) ffmpeg_version: String,
    pub(super) required_encoder: &'static str,
    pub(super) encoder_capability_verified: bool,
    pub(super) required_muxer: &'static str,
    pub(super) muxer_capability_verified: bool,
    pub(super) decoder: DecoderEvidence,
    pub(super) gif_path: String,
    pub(super) gif_sha256: String,
}

#[derive(Debug, Serialize)]
pub(super) struct PlatformExecutionEvidence {
    pub(super) current_os: &'static str,
    pub(super) executed_profiles: Vec<String>,
    pub(super) unavailable_profiles: Vec<UnavailableProfile>,
}

#[derive(Debug, Serialize)]
pub(super) struct UnavailableProfile {
    pub(super) profile: &'static str,
    pub(super) status: &'static str,
    pub(super) reason: &'static str,
}

#[derive(Debug, Serialize)]
pub(super) struct ProofScope {
    pub(super) proves: Vec<&'static str>,
    pub(super) does_not_prove: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub(super) struct FullRootManifestFrame {
    pub(super) index: usize,
    pub(super) name: &'static str,
    pub(super) input: Vec<&'static str>,
    pub(super) png_path: String,
    pub(super) evidence: RootEvidence,
}

pub(super) struct FullRootSequence {
    pub(super) steps: Vec<FullRootStep>,
}

#[cfg(test)]
#[path = "text_command_root_storybook_model/tests.rs"]
mod tests;

#[path = "text_command_root_storybook_model/full_root.rs"]
mod full_root;
