use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};

use cap_std::fs::{Dir, OpenOptions};

use std::io::Write;

use std::path::{Path, PathBuf};

use super::super::constants::{
    VARIABLE_VIEWPORT_GIF_FILENAME, VARIABLE_VIEWPORT_MANIFEST_FILENAME,
    VARIABLE_VIEWPORT_MP4_FILENAME, VARIABLE_VIEWPORT_STAGING_DIRECTORY,
};

use super::super::error::MotionArtifactError;

use super::super::validation::{expected_stage_name, io_error};

use super::error::VariableViewportMotionArtifactError;

pub(super) fn claim_public_staging_directory(
    output: &Dir,
    output_dir: &Path,
) -> Result<Dir, VariableViewportMotionArtifactError> {
    let staging_path = output_dir.join(VARIABLE_VIEWPORT_STAGING_DIRECTORY);
    match output.create_dir(VARIABLE_VIEWPORT_STAGING_DIRECTORY) {
        Ok(()) => output
            .open_dir_nofollow(VARIABLE_VIEWPORT_STAGING_DIRECTORY)
            .map_err(io_error)
            .map_err(Into::into),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            Err(VariableViewportMotionArtifactError::OccupiedOutputTarget { path: staging_path })
        }
        Err(error) => Err(io_error(error).into()),
    }
}

pub(super) fn verify_public_output_directories(
    output: &Dir,
    public_staging: &Dir,
    output_dir: &Path,
) -> Result<(), VariableViewportMotionArtifactError> {
    verify_directory_identity(output, output_dir)?;
    verify_directory_identity(
        public_staging,
        &output_dir.join(VARIABLE_VIEWPORT_STAGING_DIRECTORY),
    )
}

pub(super) fn verify_public_artifact_file(
    artifact: &same_file::Handle,
    artifact_path: &Path,
) -> Result<(), VariableViewportMotionArtifactError> {
    verify_identity(artifact, artifact_path, "file")
}

pub(super) fn verify_public_frame_files(
    frames: &[same_file::Handle],
    output_dir: &Path,
) -> Result<(), VariableViewportMotionArtifactError> {
    for (index, frame) in frames.iter().enumerate() {
        let filename = PathBuf::from(expected_stage_name(index)).with_extension("png");
        verify_public_artifact_file(
            frame,
            &output_dir
                .join(VARIABLE_VIEWPORT_STAGING_DIRECTORY)
                .join(filename),
        )?;
    }
    Ok(())
}

fn verify_directory_identity(
    directory: &Dir,
    directory_path: &Path,
) -> Result<(), VariableViewportMotionArtifactError> {
    let pinned =
        same_file::Handle::from_file(directory.try_clone().map_err(io_error)?.into_std_file())
            .map_err(io_error)?;
    verify_identity(&pinned, directory_path, "directory")
}

fn verify_identity(
    pinned: &same_file::Handle,
    current_path: &Path,
    kind: &str,
) -> Result<(), VariableViewportMotionArtifactError> {
    let current = same_file::Handle::from_path(current_path).map_err(io_error)?;
    if pinned != &current {
        return Err(io_error(std::io::Error::other(format!(
            "public artifact {kind} changed during export: {}",
            current_path.display()
        )))
        .into());
    }
    Ok(())
}

#[path = "output/output_scratch_directory.rs"]
mod output_scratch_directory;
pub(super) use output_scratch_directory::{
    open_output_directory, private_scratch_directory, publish_public_frames, publish_scratch_file,
    reject_occupied_output_targets, reject_scratch_output_overlap, write_new_output,
};
