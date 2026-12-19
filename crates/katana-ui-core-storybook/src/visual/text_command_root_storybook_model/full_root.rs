use super::{
    DecoderEvidence, FrameRate, FullRootArtifact, FullRootManifest, FullRootManifestFrame,
    FullRootSequence, Mp4Artifact, Mp4ArtifactEvidence, PAGE, Path, PlatformExecutionEvidence,
    ProofScope, ROOT_IDENTITY, UnavailableProfile,
};

impl FullRootManifest {
    pub(in super::super) fn from_sequence(
        sequence: &FullRootSequence,
        receipts: &[FullRootArtifact],
        video: &Mp4Artifact,
    ) -> Self {
        let current = std::env::consts::OS;
        let profiles = ["macos", "windows", "linux"];
        let executed_profiles = profiles
            .iter()
            .filter(|profile| **profile == current_profile(current))
            .map(|profile| (*profile).to_string())
            .collect();
        let unavailable_profiles = profiles
            .iter()
            .filter(|profile| **profile != current_profile(current))
            .map(|profile| UnavailableProfile {
                profile,
                status: "typed unavailable",
                reason: "this artifact was executed on one OS only; no cross-OS result is inferred",
            })
            .collect();
        Self {
            schema: "kuc.text-command-root-storybook",
            schema_version: 2,
            page: PAGE,
            root_identity: ROOT_IDENTITY,
            execution: PlatformExecutionEvidence {
                current_os: current,
                executed_profiles,
                unavailable_profiles,
            },
            proof_scope: full_root_proof_scope(),
            frames: sequence
                .steps
                .iter()
                .zip(receipts)
                .enumerate()
                .map(|(index, (step, receipt))| FullRootManifestFrame {
                    index,
                    name: step.name,
                    input: step.input.clone(),
                    png_path: absolute_path(receipt.png_path()),
                    evidence: step.evidence.clone(),
                })
                .collect(),
            gif_path: video.gif_path.clone(),
            gif_sha256: video.gif_sha256.clone(),
            mp4: mp4_evidence(video),
        }
    }
}

pub(in super::super) fn current_profile(current_os: &str) -> &'static str {
    match current_os {
        "macos" => "macos",
        "windows" => "windows",
        "linux" => "linux",
        _ => "unknown",
    }
}

pub(in super::super) fn absolute_path(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

pub(super) fn full_root_proof_scope() -> ProofScope {
    ProofScope {
        proves: vec![
            "one retained KUC host root facade is reused for every RawInput step",
            "final root RGBA, paint-plan, record, and AccessKit hashes are recorded per step",
            "each root event batch is forwarded once and receipt fingerprints are recorded",
            "the same root path renders Japanese, exact ⭐️ VS16, ZWJ, gutter, annotation, toolbar, context menu, and search controls",
            "the MP4 is encoded from the same root-owned RGBA frame sequence and decoded back with the required frame count",
        ],
        does_not_prove: vec![
            "host semantic actions, parser behavior, or document mutation",
            "execution on an OS listed as typed unavailable",
            "application host E2E beyond the recorded KUC root event receipts",
        ],
    }
}

pub(super) fn mp4_evidence(video: &Mp4Artifact) -> Mp4ArtifactEvidence {
    Mp4ArtifactEvidence {
        path: video.path.clone(),
        sha256: video.sha256.clone(),
        frame_sequence_sha256: video.frame_sequence_sha256.clone(),
        frame_count: video.frame_count,
        fps: FrameRate {
            numerator: video.fps.numerator,
            denominator: video.fps.denominator,
            frames_per_second: video.fps.frames_per_second,
        },
        container: video.container,
        codec: video.codec,
        pixel_format: video.pixel_format,
        ffmpeg_path: video.ffmpeg_path.clone(),
        ffmpeg_version: video.ffmpeg_version.clone(),
        required_encoder: video.required_encoder,
        encoder_capability_verified: video.encoder_capability_verified,
        required_muxer: video.required_muxer,
        muxer_capability_verified: video.muxer_capability_verified,
        decoder: DecoderEvidence {
            tool: video.decoder.tool.clone(),
            verified: video.decoder.verified,
            decoded_frame_count: video.decoder.decoded_frame_count,
            source_frame_hashes: video.decoder.source_frame_hashes.clone(),
            decoded_frame_hashes: video.decoder.decoded_frame_hashes.clone(),
        },
    }
}
