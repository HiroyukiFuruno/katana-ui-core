#[cfg(unix)]
use super::*;

#[cfg(unix)]
#[test]
fn pinned_directories_preserve_receipts_after_output_and_staging_paths_swap() {
    use std::os::unix::fs::symlink;

    let root = temp_dir("pinned-directory-path-swap");
    let source = root.join("source");
    let output = root.join("output");
    std::fs::create_dir_all(&source).expect("source directory should create");
    let sequence = variable_sequence(&source);
    let input = receipt_snapshot(&sequence);
    let output_capability = open_output_directory(&output).expect("output directory should open");
    let staging_capability = claim_public_staging_directory(&output_capability, &output)
        .expect("staging claim should succeed");
    let displaced_staging = root.join("displaced-staging");
    std::fs::rename(
        output.join(VARIABLE_VIEWPORT_STAGING_DIRECTORY),
        &displaced_staging,
    )
    .expect("staging directory should rename");
    symlink(&source, output.join(VARIABLE_VIEWPORT_STAGING_DIRECTORY))
        .expect("replacement staging symlink should create");
    let displaced_output = root.join("displaced-output");
    std::fs::rename(&output, &displaced_output).expect("output directory should rename");
    symlink(&source, &output).expect("replacement output symlink should create");

    assert_displaced_capabilities_retain_writable_handles(
        &output_capability,
        &staging_capability,
        &output,
    );

    assert_eq!(
        std::fs::read(displaced_output.join(VARIABLE_VIEWPORT_GIF_FILENAME))
            .expect("pinned GIF should remain in displaced output"),
        b"safe GIF"
    );
    assert_eq!(
        std::fs::read(displaced_staging.join("frame-000.png"),)
            .expect("pinned frame should remain in independently displaced staging"),
        b"safe frame"
    );
    assert_receipt_snapshot_is_preserved(&sequence, &input);
}

#[cfg(unix)]
pub(super) fn assert_displaced_capabilities_retain_writable_handles(
    output: &cap_std::fs::Dir,
    staging: &cap_std::fs::Dir,
    output_path: &Path,
) {
    write_new_output(
        output,
        VARIABLE_VIEWPORT_GIF_FILENAME,
        &output_path.join(VARIABLE_VIEWPORT_GIF_FILENAME),
        b"safe GIF",
    )
    .expect("pinned output should write outside replacement symlink");
    write_new_output(
        staging,
        "frame-000.png",
        &output_path
            .join(VARIABLE_VIEWPORT_STAGING_DIRECTORY)
            .join("frame-000.png"),
        b"safe frame",
    )
    .expect("pinned staging should write outside replacement symlink");
    assert!(matches!(
        verify_public_output_directories(output, staging, output_path),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::Io(_)
        ))
    ));
}

#[cfg(unix)]
pub(super) fn receipt_snapshot(sequence: &OpaqueMotionReceiptSequence) -> Vec<ReceiptSnapshot> {
    sequence
        .receipts()
        .iter()
        .map(|receipt| {
            (
                receipt.artifact().png_path().to_path_buf(),
                std::fs::read(receipt.artifact().png_path()).expect("source PNG should read"),
                receipt.artifact().manifest_path().to_path_buf(),
                std::fs::read(receipt.artifact().manifest_path())
                    .expect("source provenance should read"),
            )
        })
        .collect()
}

#[cfg(unix)]
pub(super) fn assert_receipt_snapshot_is_preserved(
    sequence: &OpaqueMotionReceiptSequence,
    input: &[ReceiptSnapshot],
) {
    for (png_path, png, manifest_path, manifest) in input {
        assert_eq!(
            std::fs::read(png_path).expect("source PNG should remain readable"),
            *png
        );
        assert_eq!(
            std::fs::read(manifest_path).expect("source provenance should remain readable"),
            *manifest
        );
    }
    assert!(load_receipts(sequence.receipts()).is_ok());
}

#[cfg(unix)]
#[test]
fn public_directory_identity_accepts_a_symlink_to_the_pinned_output() {
    use std::os::unix::fs::symlink;

    let root = temp_dir("pinned-directory-original-symlink");
    let output = root.join("output");
    let output_capability = open_output_directory(&output).expect("output directory should open");
    let staging_capability = claim_public_staging_directory(&output_capability, &output)
        .expect("staging claim should succeed");
    let displaced_output = root.join("displaced-output");
    std::fs::rename(&output, &displaced_output).expect("output directory should rename");
    symlink(&displaced_output, &output).expect("original output symlink should create");

    verify_public_output_directories(&output_capability, &staging_capability, &output)
        .expect("symlink to the pinned output should remain publishable");
}

#[cfg(unix)]
#[test]
fn public_directory_identity_preserves_missing_path_errors() {
    let root = temp_dir("pinned-directory-identity-missing-path");
    let output = root.join("output");
    let output_capability = open_output_directory(&output).expect("output directory should open");
    let staging_capability = claim_public_staging_directory(&output_capability, &output)
        .expect("staging claim should succeed");
    std::fs::remove_dir(output.join(VARIABLE_VIEWPORT_STAGING_DIRECTORY))
        .expect("staging directory should remove");

    assert!(matches!(
        verify_public_output_directories(&output_capability, &staging_capability, &output),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::Io(_)
        ))
    ));
}
