use super::*;

#[test]
fn public_frame_publisher_preserves_occupied_frame() {
    let root = temp_dir("public-frame-occupied");
    let scratch = root.join("scratch");
    std::fs::create_dir(&scratch).expect("scratch directory should create");
    let scratch_frame = scratch.join("frame-000.png");
    std::fs::write(&scratch_frame, b"normalized frame").expect("scratch frame should write");
    let output = root.join("output");
    let output_capability = open_output_directory(&output).expect("output directory should open");
    let public_staging = claim_public_staging_directory(&output_capability, &output)
        .expect("public staging directory should claim");
    let occupied = output
        .join(VARIABLE_VIEWPORT_STAGING_DIRECTORY)
        .join("frame-000.png");
    std::fs::write(&occupied, b"existing frame").expect("occupied frame should write");

    assert_eq!(
        publish_public_frames(&scratch, &public_staging, &output, 1),
        Err(VariableViewportMotionArtifactError::OccupiedOutputTarget {
            path: occupied.clone(),
        })
    );
    assert_eq!(
        std::fs::read(&occupied).expect("occupied frame should remain readable"),
        b"existing frame"
    );
    assert_eq!(
        std::fs::read(&scratch_frame).expect("scratch frame should remain readable"),
        b"normalized frame"
    );
}

#[test]
fn scratch_publisher_preserves_missing_source_io_error() {
    let root = temp_dir("scratch-publisher-source-io");
    let output = open_output_directory(&root).expect("output directory should open");
    let missing = root.join("missing-scratch-file");
    let published = root.join("output.gif");

    assert!(matches!(
        publish_scratch_file(&missing, &output, "output.gif", &published),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::Io(_)
        ))
    ));
    assert!(!published.exists());
}

#[cfg(unix)]
#[test]
fn occupied_output_preflight_preserves_metadata_io_errors() {
    let root = temp_dir("occupied-output-metadata-io");
    let output = root.join("not-a-directory");
    std::fs::write(&output, b"file").expect("output blocker should write");
    let malformed_output = cap_std::fs::Dir::from_std_file(
        std::fs::File::open(&output).expect("output blocker should open"),
    );

    assert!(matches!(
        reject_occupied_output_targets(&malformed_output, &output),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::Io(_)
        ))
    ));
}

#[test]
fn variable_viewport_writer_reports_output_metadata_errors_before_writing() {
    let root = temp_dir("output-metadata-error");
    let source = root.join("source");
    let output = root.join("not-a-directory");
    std::fs::create_dir_all(&source).expect("source directory should create");
    std::fs::write(&output, b"file").expect("output blocker should write");
    let sequence = variable_sequence(&source);

    let error = MotionArtifactWriter::new()
        .write_opaque_variable_viewport(&sequence, &output)
        .expect_err("metadata errors must stop export before writing");
    assert!(matches!(
        error,
        VariableViewportMotionArtifactError::Motion(MotionArtifactError::Io(_))
    ));
    assert!(load_receipts(sequence.receipts()).is_ok());
}

#[test]
fn variable_viewport_writer_propagates_a_missing_staged_gif_before_publication() {
    let _lock = super::super::super::TEST_ENV_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("missing-staged-gif");
    let source = root.join("source");
    let output = root.join("output");
    let ffmpeg = root.join("bin");
    std::fs::create_dir_all(&source).expect("source directory should create");
    install(
        &ffmpeg,
        &FakeFfmpegSpec {
            dimensions: Some("#dimensions 0:2x2".to_owned()),
            remove_encoded_sibling: Some(VARIABLE_VIEWPORT_GIF_FILENAME.to_owned()),
            ..FakeFfmpegSpec::default()
        },
    );
    let _path = PathEnvGuard::prepend(&ffmpeg);
    let sequence = variable_sequence(&source);
    assert!(matches!(
        MotionArtifactWriter::new().write_opaque_variable_viewport(&sequence, &output),
        Err(VariableViewportMotionArtifactError::Motion(MotionArtifactError::Io(message)))
            if message.contains("No such file") || message.contains("not find")
    ));
    for target in [
        VARIABLE_VIEWPORT_GIF_FILENAME,
        VARIABLE_VIEWPORT_MP4_FILENAME,
        VARIABLE_VIEWPORT_MANIFEST_FILENAME,
    ] {
        assert!(std::fs::symlink_metadata(output.join(target)).is_err());
    }
    assert!(load_receipts(sequence.receipts()).is_ok());
}

#[test]
fn variable_viewport_writer_rejects_decoded_hash_mismatch() {
    let _lock = super::super::super::TEST_ENV_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("decoded-hash-mismatch");
    let source = root.join("source");
    let ffmpeg = root.join("bin");
    std::fs::create_dir_all(&source).expect("source directory should create");
    let spec = FakeFfmpegSpec {
        dimensions: Some("#dimensions 0:2x2".to_owned()),
        decoded_hashes: vec![
            "0, 0, 0, 1, 6, 00112233445566778899aabbccddeeff".into(),
            "0, 1, 1, 1, 6, fedcba9876543210fedcba9876543210".into(),
        ],
        ..FakeFfmpegSpec::default()
    };
    install(&ffmpeg, &spec);
    let _path = PathEnvGuard::prepend(&ffmpeg);
    let error = MotionArtifactWriter::new()
        .write_opaque_variable_viewport(&variable_sequence(&source), &root.join("output"))
        .expect_err("decoded hashes should mismatch the normalized frame sequence");
    assert!(matches!(
        error,
        VariableViewportMotionArtifactError::Motion(MotionArtifactError::Encoder(message))
            if message.contains("decoded frame hashes do not match")
    ));
}
