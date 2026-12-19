use super::*;

#[cfg(unix)]
impl OccupiedTargetKind {
    pub(super) const ALL: [Self; 5] = [
        Self::StagingSymlink,
        Self::GifHardlink,
        Self::Mp4Symlink,
        Self::GifDanglingSymlink,
        Self::ManifestHardlink,
    ];

    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::StagingSymlink => "staging-symlink",
            Self::GifHardlink => "gif-hardlink",
            Self::Mp4Symlink => "mp4-symlink",
            Self::GifDanglingSymlink => "gif-dangling-symlink",
            Self::ManifestHardlink => "manifest-hardlink",
        }
    }

    pub(super) const fn target(self) -> &'static str {
        match self {
            Self::StagingSymlink => VARIABLE_VIEWPORT_STAGING_DIRECTORY,
            Self::GifHardlink | Self::GifDanglingSymlink => VARIABLE_VIEWPORT_GIF_FILENAME,
            Self::Mp4Symlink => VARIABLE_VIEWPORT_MP4_FILENAME,
            Self::ManifestHardlink => VARIABLE_VIEWPORT_MANIFEST_FILENAME,
        }
    }
}

pub(super) fn receipt(
    root: &Path,
    stage: &str,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> OpaqueRootArtifactReceipt {
    let mut png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(rgba, width, height, ColorType::Rgba8.into())
        .expect("test PNG should encode");
    let png_path = root.join(format!("{stage}.png"));
    let manifest_path = root.join(format!("{stage}.manifest.json"));
    std::fs::write(&png_path, &png).expect("test PNG should write");
    let root_record_hash = format!("record-{stage}");
    let pixel_hash = hash_sha256(rgba);
    let png_sha256 = hash_sha256(&png);
    std::fs::write(
        &manifest_path,
        serde_json::to_vec(&serde_json::json!({
            "width": width,
            "height": height,
            "root_record_hash": root_record_hash,
            "pixel_hash": pixel_hash,
            "png_sha256": png_sha256,
        }))
        .expect("test provenance should encode"),
    )
    .expect("test provenance should write");
    let artifact = FullRootArtifact::from_test_parts(
        stage.to_owned(),
        png_path,
        manifest_path,
        width,
        height,
        root_record_hash.clone(),
        pixel_hash,
        png_sha256,
    );
    let semantics = valid_motion_semantics(
        &root_record_hash,
        stage == "frame-000",
        stage == "frame-001",
    );
    OpaqueRootArtifactReceipt::from_test_parts(artifact, Some(semantics))
}

pub(super) fn variable_sequence(root: &Path) -> OpaqueMotionReceiptSequence {
    let mut sequence = OpaqueMotionReceiptSequence::new();
    sequence
        .push(
            "frame-000",
            receipt(root, "frame-000", 1, 1, &[255, 0, 0, 255]),
        )
        .expect("first receipt should append");
    sequence
        .push(
            "frame-001",
            receipt(root, "frame-001", 2, 2, &[0, 255, 0, 255].repeat(4)),
        )
        .expect("second receipt should append");
    sequence
}

#[cfg(unix)]
#[test]
fn variable_viewport_writer_preserves_receipts_when_output_targets_alias_inputs() {
    use std::os::unix::fs::symlink;

    for occupied_target in OccupiedTargetKind::ALL {
        let root = temp_dir(occupied_target.label());
        let source = root.join("source");
        let output = root.join("output");
        std::fs::create_dir_all(&source).expect("source directory should create");
        std::fs::create_dir_all(&output).expect("output directory should create");
        let sequence = variable_sequence(&source);
        let input = receipt_snapshot(&sequence);
        let occupied = output.join(occupied_target.target());

        match occupied_target {
            OccupiedTargetKind::StagingSymlink => {
                symlink(&source, &occupied).expect("staging symlink should create");
            }
            OccupiedTargetKind::GifHardlink => {
                std::fs::hard_link(&input[0].0, &occupied).expect("GIF hard link should create");
            }
            OccupiedTargetKind::Mp4Symlink => {
                symlink(&input[0].0, &occupied).expect("MP4 symlink should create");
            }
            OccupiedTargetKind::GifDanglingSymlink => {
                symlink(source.join("missing.png"), &occupied)
                    .expect("dangling GIF symlink should create");
            }
            OccupiedTargetKind::ManifestHardlink => {
                std::fs::hard_link(&input[0].2, &occupied)
                    .expect("manifest hard link should create");
            }
        }

        let error = MotionArtifactWriter::new()
            .write_opaque_variable_viewport(&sequence, &output)
            .expect_err("occupied output target must reject before writing");
        assert_eq!(
            error,
            VariableViewportMotionArtifactError::OccupiedOutputTarget {
                path: occupied.clone(),
            }
        );
        assert_receipt_snapshot_is_preserved(&sequence, &input);
    }
}

pub(super) fn assert_missing_and_unrelated_semantics(unrelated: &MotionFrameSemanticEvidence) {
    let missing = metadata_receipt("frame-000", 1, 1);
    assert!(matches!(
        semantic_evidence(&[missing]),
        Err(VariableViewportMotionArtifactError::InvalidSemanticEvidence(_))
    ));
    let receipt = metadata_receipt_with_semantics("frame-000", 1, 1, Some(unrelated.clone()));
    assert!(matches!(
        semantic_evidence(&[receipt]),
        Err(VariableViewportMotionArtifactError::UnrelatedSemanticEvidence { .. })
    ));
}
