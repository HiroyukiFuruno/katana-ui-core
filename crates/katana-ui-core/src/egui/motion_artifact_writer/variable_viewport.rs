mod error;
mod frames;
mod frames_decode;
mod output;
mod semantic;
mod writer_parts;

pub use error::VariableViewportMotionArtifactError;

use crate::egui::OpaqueMotionReceiptSequence;
use std::path::Path;

use super::constants::{
    DEFAULT_ENCODER, DEFAULT_FPS_DENOMINATOR, DEFAULT_FPS_NUMERATOR, DEFAULT_MUXER,
    VARIABLE_VIEWPORT_GIF_FILENAME, VARIABLE_VIEWPORT_MANIFEST_FILENAME,
    VARIABLE_VIEWPORT_MP4_FILENAME, VARIABLE_VIEWPORT_SCHEMA,
};
use super::error::MotionArtifactError;
use super::ffmpeg::Ffmpeg;
use super::process::{json_error, write_gif};
use super::types::{
    MotionArtifactSettings, MotionArtifactWriter, VariableViewportMotionArtifact,
    VariableViewportMotionArtifactManifest,
};
use super::validation::{hash_sha256, io_error, validate_settings};
use frames::{load_receipts, normalize_frames, write_staging_frames};
use output::{
    claim_public_staging_directory, open_output_directory, private_scratch_directory,
    publish_public_frames, publish_scratch_file, reject_occupied_output_targets,
    reject_scratch_output_overlap, verify_public_artifact_file, verify_public_frame_files,
    verify_public_output_directories, write_new_output,
};
use semantic::semantic_evidence;

impl MotionArtifactWriter {
    /// KUC 発行の可変 viewport シーケンスから固定 canvas の成果物を 1 つ出力する。
    ///
    /// `output_dir` 自体は既存でもよいが、staging directory、GIF、MP4、manifest の各出力先は
    /// 存在してはならない。再出力には新しい出力先を使用する。
    /// export が失敗した場合、writer 自身が作成した staging と一部の出力が残ることがある。
    /// pathname の identity 検証は各検証時点の観測であり、出力 namespace をロックしない。
    /// 安定した成果物 path が必要な間は、caller が出力先への外部変更を防ぐこと。
    pub fn write_opaque_variable_viewport(
        &self,
        sequence: &OpaqueMotionReceiptSequence,
        output_dir: &Path,
    ) -> Result<VariableViewportMotionArtifact, VariableViewportMotionArtifactError> {
        let (loaded, semantic_evidence, settings) =
            prepared_variable_viewport(sequence, output_dir)?;
        let (output, scratch, public_staging) =
            writer_parts::prepare_output_directories(output_dir)?;
        let scratch_dir = scratch.path();
        let normalized = normalize_frames(&loaded.images, settings.width, settings.height);
        write_staging_frames(&normalized, scratch_dir)?;

        let gif_path = output_dir.join(VARIABLE_VIEWPORT_GIF_FILENAME);
        let scratch_gif_path = scratch_dir.join(VARIABLE_VIEWPORT_GIF_FILENAME);
        write_gif(&normalized, &scratch_gif_path, settings.fps_denominator).map_err(io_error)?;
        let mp4_path = output_dir.join(VARIABLE_VIEWPORT_MP4_FILENAME);
        let scratch_mp4_path = scratch_dir.join(VARIABLE_VIEWPORT_MP4_FILENAME);
        let (ffmpeg, source_evidence, decoded_evidence) = writer_parts::encode_frames(
            &scratch_mp4_path,
            scratch_dir,
            normalized.len(),
            settings,
        )?;

        let manifest_path = output_dir.join(VARIABLE_VIEWPORT_MANIFEST_FILENAME);
        let manifest = writer_parts::build_manifest(
            loaded,
            semantic_evidence,
            settings,
            normalized.len(),
            ffmpeg,
            source_evidence,
            decoded_evidence,
            (&gif_path, &scratch_gif_path),
            (&mp4_path, &scratch_mp4_path),
        )?;
        writer_parts::publish_artifacts(
            &output,
            &public_staging,
            output_dir,
            scratch_dir,
            (&gif_path, &scratch_gif_path),
            (&mp4_path, &scratch_mp4_path),
            &manifest_path,
            &manifest,
            normalized.len(),
        )?;

        Ok(VariableViewportMotionArtifact::from_parts(
            manifest,
            manifest_path,
        ))
    }
}

fn prepared_variable_viewport(
    sequence: &OpaqueMotionReceiptSequence,
    output_dir: &Path,
) -> Result<
    (
        frames::LoadedReceipts,
        crate::egui::VariableViewportSemanticEvidence,
        MotionArtifactSettings,
    ),
    VariableViewportMotionArtifactError,
> {
    if output_dir.to_str().is_none() {
        return Err(MotionArtifactError::InvalidSettings.into());
    }
    if sequence.is_empty() {
        return Err(MotionArtifactError::EmptySequence.into());
    }
    let loaded = load_receipts(sequence.receipts())?;
    let width = loaded
        .source_viewports
        .iter()
        .map(|viewport| viewport.width)
        .max()
        .ok_or(MotionArtifactError::EmptySequence)?;
    let height = loaded
        .source_viewports
        .iter()
        .map(|viewport| viewport.height)
        .max()
        .ok_or(MotionArtifactError::EmptySequence)?;
    let settings = MotionArtifactSettings {
        expected_frame_count: loaded.images.len(),
        width,
        height,
        fps_numerator: DEFAULT_FPS_NUMERATOR,
        fps_denominator: DEFAULT_FPS_DENOMINATOR,
    };
    validate_settings(settings)?;
    Ok((loaded, semantic_evidence(sequence.receipts())?, settings))
}

#[cfg(test)]
#[path = "variable_viewport/tests.rs"]
mod tests;
