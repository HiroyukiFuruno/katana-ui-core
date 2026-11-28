use super::super::ffmpeg::FrameEvidence;
use super::Ffmpeg;
use super::frames::LoadedReceipts;
use super::{
    DEFAULT_ENCODER, DEFAULT_MUXER, MotionArtifactError, MotionArtifactSettings,
    VARIABLE_VIEWPORT_GIF_FILENAME, VARIABLE_VIEWPORT_MANIFEST_FILENAME,
    VARIABLE_VIEWPORT_MP4_FILENAME, VARIABLE_VIEWPORT_SCHEMA, VariableViewportMotionArtifactError,
    VariableViewportMotionArtifactManifest, hash_sha256, io_error, json_error,
};
use super::{
    claim_public_staging_directory, open_output_directory, private_scratch_directory,
    reject_occupied_output_targets, reject_scratch_output_overlap,
};
use super::{
    publish_public_frames, publish_scratch_file, verify_public_artifact_file,
    verify_public_frame_files, verify_public_output_directories, write_new_output,
};
use cap_std::fs::Dir;
use std::path::Path;

pub(super) fn encode_frames(
    scratch_mp4_path: &Path,
    scratch_dir: &Path,
    count: usize,
    settings: MotionArtifactSettings,
) -> Result<(Ffmpeg, FrameEvidence, FrameEvidence), VariableViewportMotionArtifactError> {
    let width = settings.width;
    let height = settings.height;
    let ffmpeg = Ffmpeg::discover()?;
    if ffmpeg.path.to_str().is_none() {
        return Err(MotionArtifactError::InvalidSettings.into());
    }
    let source_evidence = ffmpeg.source_evidence(scratch_dir, count, settings)?;
    ffmpeg.encode(scratch_mp4_path, scratch_dir, count, settings)?;
    let decoded_evidence = ffmpeg.decode(scratch_mp4_path)?;
    if decoded_evidence.frame_hashes.len() != count
        || decoded_evidence.width != width
        || decoded_evidence.height != height
    {
        return Err(MotionArtifactError::Encoder(format!(
            "decoded variable viewport evidence mismatch: frames={}, dimensions={}x{}",
            decoded_evidence.frame_hashes.len(),
            decoded_evidence.width,
            decoded_evidence.height
        ))
        .into());
    }
    if source_evidence.frame_hashes != decoded_evidence.frame_hashes {
        return Err(MotionArtifactError::Encoder(
            "decoded frame hashes do not match the normalized PNG frame sequence".into(),
        )
        .into());
    }

    Ok((ffmpeg, source_evidence, decoded_evidence))
}

pub(super) fn build_manifest(
    loaded: LoadedReceipts,
    semantic_evidence: crate::egui::VariableViewportSemanticEvidence,
    settings: MotionArtifactSettings,
    count: usize,
    ffmpeg: Ffmpeg,
    source_evidence: FrameEvidence,
    decoded_evidence: FrameEvidence,
    gif: (&Path, &Path),
    mp4: (&Path, &Path),
) -> Result<VariableViewportMotionArtifactManifest, VariableViewportMotionArtifactError> {
    let width = settings.width;
    let height = settings.height;
    let mut manifest = VariableViewportMotionArtifactManifest {
        schema: VARIABLE_VIEWPORT_SCHEMA,
        source_frame_count: count,
        decoded_frame_count: decoded_evidence.frame_hashes.len(),
        width,
        height,
        source_viewports: loaded.source_viewports,
        source_png_sha256: loaded.source_png_sha256,
        source_frame_hashes: source_evidence.frame_hashes,
        decoded_frame_hashes: decoded_evidence.frame_hashes,
        root_record_hashes: loaded.root_record_hashes,
        semantic_evidence,
        frame_sequence_sha256: loaded.frame_sequence_sha256,
        gif_path: gif.0.display().to_string(),
        gif_sha256: hash_sha256(&std::fs::read(gif.1).map_err(io_error)?),
        mp4_path: mp4.0.display().to_string(),
        mp4_sha256: hash_sha256(&std::fs::read(mp4.1).map_err(io_error)?),
        ffmpeg_path: ffmpeg.path.display().to_string(),
        ffmpeg_version: ffmpeg.version,
        encoder: DEFAULT_ENCODER,
        muxer: DEFAULT_MUXER,
        canonical_sha256: String::new(),
    };
    manifest.canonical_sha256 = hash_sha256(&serde_json::to_vec(&manifest).map_err(json_error)?);
    Ok(manifest)
}

pub(super) fn publish_artifacts(
    output: &Dir,
    public_staging: &Dir,
    output_dir: &Path,
    scratch_dir: &Path,
    gif_paths: (&Path, &Path),
    mp4_paths: (&Path, &Path),
    manifest_path: &Path,
    manifest: &VariableViewportMotionArtifactManifest,
    count: usize,
) -> Result<(), VariableViewportMotionArtifactError> {
    verify_public_output_directories(output, public_staging, output_dir)?;
    let frames = publish_public_frames(scratch_dir, public_staging, output_dir, count)?;
    let gif = publish_scratch_file(
        gif_paths.1,
        output,
        VARIABLE_VIEWPORT_GIF_FILENAME,
        gif_paths.0,
    )?;
    let mp4 = publish_scratch_file(
        mp4_paths.1,
        output,
        VARIABLE_VIEWPORT_MP4_FILENAME,
        mp4_paths.0,
    )?;
    let manifest_file = write_new_output(
        output,
        VARIABLE_VIEWPORT_MANIFEST_FILENAME,
        manifest_path,
        &serde_json::to_vec_pretty(manifest).map_err(json_error)?,
    )?;
    verify_public_output_directories(output, public_staging, output_dir)?;
    verify_public_artifact_file(&gif, gif_paths.0)?;
    verify_public_artifact_file(&mp4, mp4_paths.0)?;
    verify_public_artifact_file(&manifest_file, manifest_path)?;
    verify_public_frame_files(&frames, output_dir)?;
    Ok(())
}

pub(super) fn prepare_output_directories(
    output_dir: &Path,
) -> Result<(Dir, tempfile::TempDir, Dir), VariableViewportMotionArtifactError> {
    let output = open_output_directory(output_dir)?;
    reject_occupied_output_targets(&output, output_dir)?;
    let temporary_parent = std::env::temp_dir();
    let scratch = private_scratch_directory(&temporary_parent)?;
    let scratch_dir = scratch.path();
    reject_scratch_output_overlap(scratch_dir, output_dir)?;
    let public_staging = claim_public_staging_directory(&output, output_dir)?;
    Ok((output, scratch, public_staging))
}
