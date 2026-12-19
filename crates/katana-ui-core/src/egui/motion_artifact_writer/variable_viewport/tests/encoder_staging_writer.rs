use super::*;

#[cfg(unix)]
impl ReplacementKind {
    pub(super) const ALL: [Self; 4] = [
        Self::Regular,
        Self::Hardlink,
        Self::Symlink,
        Self::DanglingSymlink,
    ];

    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::Regular => "regular",
            Self::Hardlink => "hardlink",
            Self::Symlink => "symlink",
            Self::DanglingSymlink => "dangling-symlink",
        }
    }
}

pub(super) fn temp_dir(label: &str) -> std::path::PathBuf {
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "kuc-variable-motion-{label}-{}-{sequence}",
        std::process::id()
    ));
    std::fs::create_dir_all(&path).expect("test directory should create");
    path
}

pub(super) fn metadata_receipt(stage: &str, width: u32, height: u32) -> OpaqueRootArtifactReceipt {
    metadata_receipt_with_semantics(stage, width, height, None)
}

#[test]
fn staging_encoder_maps_writer_failure_to_invalid_png() {
    let root = temp_dir("readonly-png-writer");
    let readonly_path = root.join("readonly.bin");
    std::fs::write(&readonly_path, []).expect("read-only fixture should write");
    let mut readonly = std::fs::File::open(readonly_path).expect("fixture should open read-only");
    let image = RgbaImage::from_pixel(1, 1, Rgba([255, 0, 0, 255]));
    assert!(matches!(
        frames::encode_staging_frame(&image, Path::new("frame-000.png"), &mut readonly),
        Err(MotionArtifactError::InvalidPng { .. })
    ));
}

#[test]
fn staging_encoder_writes_and_decodes_png_with_a_file() {
    let root = temp_dir("file-png-writer");
    let path = root.join("frame-000.png");
    let image = RgbaImage::from_pixel(1, 1, Rgba([1, 2, 3, u8::MAX]));
    let mut writer = std::fs::File::create(&path).expect("PNG output should create");

    frames::encode_staging_frame(&image, &path, &mut writer)
        .expect("PNG should encode through a file");

    assert_eq!(
        image::open(&path)
            .expect("encoded PNG should decode")
            .to_rgba8()
            .get_pixel(0, 0)
            .0,
        [1, 2, 3, u8::MAX]
    );
}

#[test]
fn staging_frame_writer_propagates_encoder_failure_without_publishing_a_frame() {
    let root = temp_dir("staging-encoder-failure");
    let staging = root.join("staging");
    std::fs::create_dir(&staging).expect("staging directory should create");
    let image = RgbaImage::from_pixel(1, 1, Rgba([255, 0, 0, 255]));
    let mut failing_encoder =
        |_image: &RgbaImage, path: &Path, _writer: &mut dyn std::io::Write| {
            Err(MotionArtifactError::InvalidPng {
                path: path.to_path_buf(),
                reason: "fixture encoder failure".into(),
            })
        };

    assert!(matches!(
        frames::write_staging_frames_with_encoder(&[image], &staging, &mut failing_encoder),
        Err(MotionArtifactError::InvalidPng { .. })
    ));
    assert!(
        !staging.join("frame-000.png").exists(),
        "a failed encoder must not publish a partial frame"
    );
}

#[test]
fn variable_viewport_writer_rejects_empty_sequence() {
    let root = temp_dir("empty");
    assert_eq!(
        MotionArtifactWriter::new()
            .write_opaque_variable_viewport(&OpaqueMotionReceiptSequence::new(), &root,),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::EmptySequence
        ))
    );
}

#[test]
fn normalized_working_set_accepts_a_valid_nonempty_receipt() {
    let root = temp_dir("working-set");
    let receipt = receipt(&root, "frame-000", 1, 1, &[255, 0, 0, 255]);

    assert!(frames::validate_normalized_working_set(&[receipt]).is_ok());
}

#[cfg(unix)]
#[test]
fn public_artifact_identity_rejects_replaced_entries() {
    for filename in [
        VARIABLE_VIEWPORT_GIF_FILENAME,
        VARIABLE_VIEWPORT_MP4_FILENAME,
        VARIABLE_VIEWPORT_MANIFEST_FILENAME,
    ] {
        let root = temp_dir(&format!("pinned-artifact-identity-{filename}"));
        let output = root.join("output");
        let output_capability =
            open_output_directory(&output).expect("output directory should open");
        let artifact_path = output.join(filename);
        let artifact = write_new_output(
            &output_capability,
            filename,
            &artifact_path,
            b"published artifact",
        )
        .expect("pinned artifact should write");
        verify_public_artifact_file(&artifact, &artifact_path)
            .expect("unchanged artifact should verify");

        let same_file_alias = output.join(format!("{filename}.same-file"));
        std::fs::hard_link(&artifact_path, &same_file_alias)
            .expect("same-file alias should create");
        std::fs::remove_file(&artifact_path).expect("published artifact should remove");
        std::fs::hard_link(&same_file_alias, &artifact_path)
            .expect("same-file replacement should create");
        verify_public_artifact_file(&artifact, &artifact_path)
            .expect("same file alias should remain publishable");

        for replacement in ReplacementKind::ALL {
            std::fs::remove_file(&artifact_path)
                .expect("same-file artifact should remove before replacement");
            replace_pinned_file(&output, &artifact_path, replacement, b"unrelated artifact");
            assert!(matches!(
                verify_public_artifact_file(&artifact, &artifact_path),
                Err(VariableViewportMotionArtifactError::Motion(
                    MotionArtifactError::Io(_)
                ))
            ));
        }
    }
}
