use super::*;

#[cfg(unix)]
#[test]
fn public_frame_identity_rejects_replaced_entries_in_an_unchanged_staging_directory() {
    for replacement in ReplacementKind::ALL {
        let root = temp_dir(&format!("pinned-frame-identity-{}", replacement.label()));
        let output = root.join("output");
        let output_capability =
            open_output_directory(&output).expect("output directory should open");
        let staging_capability = claim_public_staging_directory(&output_capability, &output)
            .expect("staging claim should succeed");
        let frame_path = output
            .join(VARIABLE_VIEWPORT_STAGING_DIRECTORY)
            .join("frame-000.png");
        let frame = write_new_output(
            &staging_capability,
            "frame-000.png",
            &frame_path,
            b"normalized frame",
        )
        .expect("pinned frame should write");
        verify_public_output_directories(&output_capability, &staging_capability, &output)
            .expect("unchanged public directories should verify");
        verify_public_frame_files(std::slice::from_ref(&frame), &output)
            .expect("unchanged public frame should verify");

        std::fs::remove_file(&frame_path).expect("public frame should remove before replacement");
        replace_pinned_file(&output, &frame_path, replacement, b"unrelated frame");

        verify_public_output_directories(&output_capability, &staging_capability, &output)
            .expect("staging directory identity should remain unchanged");
        assert!(matches!(
            verify_public_frame_files(std::slice::from_ref(&frame), &output),
            Err(VariableViewportMotionArtifactError::Motion(
                MotionArtifactError::Io(_)
            ))
        ));
    }
}

#[cfg(unix)]
pub(super) fn replace_pinned_file(
    output: &Path,
    target: &Path,
    replacement: ReplacementKind,
    bytes: &[u8],
) {
    use std::os::unix::fs::symlink;

    let replacement_path = output.join(format!("replacement.{}", replacement.label()));
    match replacement {
        ReplacementKind::Regular => {
            std::fs::write(target, bytes).expect("regular replacement should write")
        }
        ReplacementKind::Hardlink => {
            std::fs::write(&replacement_path, bytes).expect("hard-link source should write");
            std::fs::hard_link(&replacement_path, target)
                .expect("hard-link replacement should create");
        }
        ReplacementKind::Symlink => {
            std::fs::write(&replacement_path, bytes).expect("symlink target should write");
            symlink(&replacement_path, target).expect("symlink replacement should create");
        }
        ReplacementKind::DanglingSymlink => {
            symlink(&replacement_path, target).expect("dangling symlink replacement should create");
        }
    }
}

#[test]
fn pinned_output_preserves_io_errors() {
    let root = temp_dir("pinned-output-io");
    let output = open_output_directory(&root).expect("output directory should open");
    let staged = root.join("staged-output");
    std::fs::write(&staged, b"staged output").expect("staged output should write");

    assert!(matches!(
        publish_scratch_file(
            &staged,
            &output,
            Path::new("missing-parent").join("output.gif"),
            &root.join("missing-parent").join("output.gif"),
        ),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::Io(_)
        ))
    ));
    assert!(matches!(
        publish_scratch_file(
            &staged,
            &output,
            "missing-parent/output.gif",
            &root.join("missing-parent").join("output.gif"),
        ),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::Io(_)
        ))
    ));
}

#[test]
fn staging_and_public_frame_writes_preserve_io_errors() {
    let root = temp_dir("staging-public-frame-io");
    let staging_file = root.join("staging-file");
    std::fs::write(&staging_file, b"not a directory").expect("staging file blocker should write");
    let image = RgbaImage::from_pixel(1, 1, Rgba([1, 2, 3, u8::MAX]));

    assert!(matches!(
        write_staging_frames(&[image], &staging_file),
        Err(MotionArtifactError::Io(_))
    ));

    let scratch = root.join("scratch");
    std::fs::create_dir(&scratch).expect("scratch directory should create");
    let output = root.join("output");
    let output_capability = open_output_directory(&output).expect("output directory should open");
    let public_staging = claim_public_staging_directory(&output_capability, &output)
        .expect("public staging directory should claim");

    assert!(matches!(
        publish_public_frames(&scratch, &public_staging, &output, 1),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::Io(_)
        ))
    ));
    assert!(
        !output
            .join(VARIABLE_VIEWPORT_STAGING_DIRECTORY)
            .join("frame-000.png")
            .exists()
    );
}

#[cfg(unix)]
#[test]
fn public_staging_claim_preserves_io_errors_after_pinned_output_removal() {
    let root = temp_dir("removed-pinned-output");
    let output = root.join("output");
    let output_capability = open_output_directory(&output).expect("output directory should open");
    std::fs::remove_dir(&output).expect("empty output directory should remove");

    assert!(matches!(
        claim_public_staging_directory(&output_capability, &output),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::Io(_)
        ))
    ));
}
