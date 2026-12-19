use super::*;

#[test]
fn normalized_working_set_rejects_extreme_cross_axis_canvas_before_decode() {
    let receipts = [
        metadata_receipt("frame-000", 1_000_000, 1),
        metadata_receipt("frame-001", 1, 1_000_000),
    ];
    assert!(matches!(
        load_receipts(&receipts),
        Err(MotionArtifactError::InvalidSettings)
    ));
    let normal = [
        metadata_receipt("frame-000", 1280, 720),
        metadata_receipt("frame-001", 900, 520),
    ];
    assert!(frames::validate_normalized_working_set(&normal).is_ok());
    let overflow = [metadata_receipt("frame-000", u32::MAX, u32::MAX)];
    assert_eq!(
        frames::validate_normalized_working_set(&overflow),
        Err(MotionArtifactError::InvalidSettings)
    );
}

#[cfg(unix)]
#[test]
fn variable_viewport_writer_rejects_non_utf8_output_before_any_writes() {
    use std::os::unix::ffi::OsStringExt;

    let root = temp_dir("non-utf8-output");
    let output = root.join(std::ffi::OsString::from_vec(vec![b'o', 0xff]));
    assert_eq!(
        MotionArtifactWriter::new()
            .write_opaque_variable_viewport(&OpaqueMotionReceiptSequence::new(), &output),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::InvalidSettings
        ))
    );
    assert!(!output.exists(), "invalid output must not be created");
}

#[test]
fn variable_receipt_validation_rejects_stage_and_missing_files() {
    let root = temp_dir("receipt-structure");
    let first = receipt(&root, "frame-000", 1, 1, &[255, 0, 0, 255]);
    let second_root = root.join("second");
    std::fs::create_dir_all(&second_root).expect("second root should create");
    let duplicate = receipt(&second_root, "frame-000", 1, 1, &[0, 255, 0, 255]);
    assert!(matches!(
        load_receipts(&[first, duplicate]),
        Err(MotionArtifactError::DuplicateStage(_))
    ));

    let stale = receipt(&root, "frame-001", 1, 1, &[255, 0, 0, 255]);
    assert!(matches!(
        load_receipts(&[stale]),
        Err(MotionArtifactError::StaleStage { .. })
    ));

    let missing_png = receipt(&root, "frame-000", 1, 1, &[255, 0, 0, 255]);
    std::fs::remove_file(missing_png.artifact().png_path()).expect("test PNG should remove");
    assert!(matches!(
        load_receipts(&[missing_png]),
        Err(MotionArtifactError::MissingPng(_))
    ));

    let missing_manifest = receipt(&root, "frame-000", 1, 1, &[255, 0, 0, 255]);
    std::fs::remove_file(missing_manifest.artifact().manifest_path())
        .expect("test provenance should remove");
    assert!(matches!(
        load_receipts(&[missing_manifest]),
        Err(MotionArtifactError::MissingProvenance(_))
    ));

    let invalid_provenance = receipt(&root, "frame-000", 1, 1, &[255, 0, 0, 255]);
    std::fs::write(invalid_provenance.artifact().manifest_path(), b"{")
        .expect("test provenance should become invalid JSON");
    assert!(matches!(
        load_receipts(&[invalid_provenance]),
        Err(MotionArtifactError::Json(_))
    ));
}

#[test]
fn variable_receipt_validation_bounds_encoded_png_and_provenance_reads() {
    let root = temp_dir("bounded-receipt-inputs");
    let oversized_png = receipt(&root, "frame-000", 1, 1, &[255, 0, 0, 255]);
    std::fs::OpenOptions::new()
        .write(true)
        .open(oversized_png.artifact().png_path())
        .expect("PNG fixture should open")
        .set_len(frames::MAX_VARIABLE_VIEWPORT_ENCODED_PNG_BYTES + 1)
        .expect("PNG fixture should become sparse and oversized");
    assert!(matches!(
        load_receipts(&[oversized_png]),
        Err(MotionArtifactError::InvalidSettings)
    ));

    let provenance_root = root.join("provenance");
    std::fs::create_dir(&provenance_root).expect("provenance root should create");
    let oversized_provenance = receipt(&provenance_root, "frame-000", 1, 1, &[0, 255, 0, 255]);
    std::fs::OpenOptions::new()
        .write(true)
        .open(oversized_provenance.artifact().manifest_path())
        .expect("provenance fixture should open")
        .set_len(frames::MAX_VARIABLE_VIEWPORT_PROVENANCE_BYTES + 1)
        .expect("provenance fixture should become sparse and oversized");
    assert!(matches!(
        load_receipts(&[oversized_provenance]),
        Err(MotionArtifactError::InvalidSettings)
    ));
}

#[test]
fn scratch_directory_rejects_a_caller_output_overlap() {
    let root = temp_dir("scratch-output-overlap");
    let output = root.join("output");
    let scratch = output.join("scratch");
    std::fs::create_dir_all(&scratch).expect("overlapping scratch should create");
    assert_eq!(
        reject_scratch_output_overlap(&scratch, &output),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::InvalidSettings
        ))
    );
    assert!(matches!(
        reject_scratch_output_overlap(&root.join("missing"), &output),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::Io(_)
        ))
    ));
}

#[cfg(unix)]
#[test]
fn private_scratch_directory_rejects_a_non_utf8_parent_before_creation() {
    use std::os::unix::ffi::OsStringExt;

    let root = temp_dir("non-utf8-scratch-parent");
    let temporary_parent = root.join(std::ffi::OsString::from_vec(vec![b't', 0xff]));
    assert!(matches!(
        private_scratch_directory(&temporary_parent),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::InvalidSettings
        ))
    ));
    assert!(
        !temporary_parent.exists(),
        "rejected temporary parent must not be created"
    );
}
