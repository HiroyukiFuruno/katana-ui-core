use super::*;

impl PathEnvGuard {
    pub(super) fn prepend(root: &Path) -> Self {
        let saved = std::env::var_os("PATH");
        let existing = saved.as_ref().expect("test process defines PATH");
        let replacement = std::env::join_paths(
            std::iter::once(root.to_path_buf()).chain(std::env::split_paths(existing)),
        )
        .expect("PATH should join");
        /* SAFETY: the global test lock serializes PATH mutation. */
        unsafe { std::env::set_var("PATH", replacement) };
        Self(saved)
    }
}

impl Drop for PathEnvGuard {
    fn drop(&mut self) {
        if let Some(saved) = self.0.take() {
            /* SAFETY: restore PATH before releasing the global test lock. */
            unsafe { std::env::set_var("PATH", saved) };
        }
    }
}

#[test]
fn path_env_guard_without_a_saved_path_is_a_noop() {
    drop(PathEnvGuard(None));
}

#[test]
fn variable_viewport_writer_preserves_source_and_normalized_evidence() {
    let _lock = super::super::super::TEST_ENV_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("success");
    let source = root.join("source");
    let output = root.join("output");
    let ffmpeg = root.join("bin");
    std::fs::create_dir_all(&source).expect("source directory should create");
    let spec = FakeFfmpegSpec {
        dimensions: Some("#dimensions 0:2x2".to_owned()),
        ..FakeFfmpegSpec::default()
    };
    install(&ffmpeg, &spec);
    let _path = PathEnvGuard::prepend(&ffmpeg);
    let sequence = variable_sequence(&source);

    let artifact = MotionArtifactWriter::new()
        .write_opaque_variable_viewport(&sequence, &output)
        .expect("variable viewport artifact should write");
    let manifest = artifact.manifest();
    assert_variable_viewport_manifest(manifest);
    assert_published_variable_viewport_files(&artifact, &output);
    assert_normalized_variable_viewport_frame(&output);
}

pub(super) fn assert_variable_viewport_manifest(manifest: &VariableViewportMotionArtifactManifest) {
    assert_eq!(manifest.schema, VARIABLE_VIEWPORT_SCHEMA);
    assert_eq!(manifest.source_frame_count, 2);
    assert_eq!(manifest.decoded_frame_count, 2);
    assert_eq!((manifest.width, manifest.height), (2, 2));
    assert_eq!(
        manifest.source_viewports,
        vec![
            VariableViewportSourceViewport {
                width: 1,
                height: 1,
            },
            VariableViewportSourceViewport {
                width: 2,
                height: 2,
            },
        ]
    );
    assert_eq!(manifest.source_png_sha256.len(), 2);
    assert_eq!(manifest.source_frame_hashes, manifest.decoded_frame_hashes);
    assert_eq!(
        manifest.root_record_hashes,
        ["record-frame-000", "record-frame-001"]
    );
    assert_eq!(
        manifest.semantic_evidence.star_scalar_sequence,
        vec![0x2b50, 0xfe0f]
    );
    assert!(manifest.semantic_evidence.ime_preedit_event_seen);
    assert!(manifest.semantic_evidence.ime_commit_event_seen);
    assert_eq!(manifest.semantic_evidence.hit_test_count, 1);
    assert_eq!(
        manifest.semantic_evidence.root_record_hashes,
        ["record-frame-000", "record-frame-001"]
    );
    assert!(!manifest.canonical_sha256.is_empty());
}

pub(super) fn assert_published_variable_viewport_files(
    artifact: &VariableViewportMotionArtifact,
    output: &Path,
) {
    let manifest = artifact.manifest();
    assert!(artifact.manifest_path().is_file());
    let staging = output.join(VARIABLE_VIEWPORT_STAGING_DIRECTORY);
    for index in 0..manifest.source_frame_count {
        assert!(
            staging
                .join(super::super::super::validation::expected_stage_name(index))
                .with_extension("png")
                .is_file(),
            "public staging must contain normalized frame {index}"
        );
    }
    assert_eq!(
        hash_sha256(
            &std::fs::read(output.join(VARIABLE_VIEWPORT_GIF_FILENAME))
                .expect("published GIF should read"),
        ),
        manifest.gif_sha256
    );
    assert_eq!(
        hash_sha256(
            &std::fs::read(output.join(VARIABLE_VIEWPORT_MP4_FILENAME))
                .expect("published MP4 should read"),
        ),
        manifest.mp4_sha256
    );
}

pub(super) fn assert_normalized_variable_viewport_frame(output: &Path) {
    let staging = output.join(VARIABLE_VIEWPORT_STAGING_DIRECTORY);
    let normalized = image::open(staging.join("frame-000.png"))
        .expect("normalized frame should decode")
        .to_rgba8();
    assert_eq!(normalized.get_pixel(0, 0).0, [255, 0, 0, 255]);
    assert_eq!(normalized.get_pixel(1, 1).0, [0, 0, 0, 255]);
}

#[test]
fn variable_viewport_writer_rejects_decoded_evidence_mismatch() {
    let _lock = super::super::super::TEST_ENV_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("decoded-mismatch");
    let source = root.join("source");
    let ffmpeg = root.join("bin");
    std::fs::create_dir_all(&source).expect("source directory should create");
    install(&ffmpeg, &FakeFfmpegSpec::default());
    let _path = PathEnvGuard::prepend(&ffmpeg);
    let error = MotionArtifactWriter::new()
        .write_opaque_variable_viewport(&variable_sequence(&source), &root.join("output"))
        .expect_err("decoded dimensions should mismatch the normalized canvas");
    assert!(matches!(
        error,
        VariableViewportMotionArtifactError::Motion(MotionArtifactError::Encoder(message))
            if message.contains("decoded variable viewport evidence mismatch")
    ));
}
