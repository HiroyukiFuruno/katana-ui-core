use super::*;

impl PathEnvGuard {
    pub(super) fn with_root(root: &std::path::Path) -> Self {
        let saved = std::env::var_os("PATH");
        let existing = saved.as_ref().expect("test process must define PATH");
        let replacement = std::env::join_paths(
            std::iter::once(root.to_path_buf()).chain(std::env::split_paths(existing)),
        )
        .expect("path join should build");
        /* SAFETY: test-local PATH mutation is isolated and restored on Drop. */
        unsafe { std::env::set_var("PATH", replacement) };
        Self { saved }
    }
}

impl Drop for PathEnvGuard {
    fn drop(&mut self) {
        if let Some(path) = self.saved.take() {
            /* SAFETY: restore PATH when guard exits to avoid leaking test state. */
            unsafe { std::env::set_var("PATH", path) };
        }
    }
}

pub(super) fn with_fake_ffmpeg<R>(
    decode_dimensions: &str,
    test: impl FnOnce(&std::path::Path) -> R,
) -> R {
    let _guard = super::super::super::TEST_ENV_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = tempfile_dir("motion-process-ffmpeg");
    let spec = FakeFfmpegSpec {
        dimensions: Some(decode_dimensions.into()),
        ..FakeFfmpegSpec::default()
    };
    let _executable = install(&root, &spec);
    let _path = PathEnvGuard::with_root(&root);
    test(&root)
}

pub(super) fn with_fake_ffmpeg_hash_series(
    source_hashes: &[&str],
    decoded_hashes: &[&str],
    test: impl FnOnce(&std::path::Path),
) {
    let _guard = super::super::super::TEST_ENV_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = tempfile_dir("motion-process-ffmpeg-hash-series");
    let spec = FakeFfmpegSpec {
        source_hashes: source_hashes.iter().map(|hash| (*hash).into()).collect(),
        decoded_hashes: decoded_hashes.iter().map(|hash| (*hash).into()).collect(),
        ..FakeFfmpegSpec::default()
    };
    let _executable = install(&root, &spec);
    let _path = PathEnvGuard::with_root(&root);
    test(&root)
}

#[test]
fn write_rejects_mismatched_decoded_frame_hashes() {
    let first = receipt("frame-000", 2, 1, &[255, 0, 0, 255, 0, 255, 0, 255]);
    let second = receipt("frame-001", 2, 1, &[0, 255, 0, 255, 255, 0, 0, 255]);
    with_fake_ffmpeg_hash_series(
        &[
            "0, 0, 0, 1, 6, 0123456789abcdef0123456789abcdef",
            "0, 0, 1, 1, 6, fedcba9876543210fedcba9876543210",
        ],
        &[
            "0, 0, 0, 1, 6, 0123456789abcdef0123456789abcdef",
            "0, 1, 1, 1, 6, 00112233445566778899aabbccddeeff",
        ],
        |output| {
            let error = MotionArtifactWriter::new()
                .write(
                    &[first, second],
                    output,
                    MotionArtifactSettings::new(2, 2, 1),
                )
                .expect_err("frame hashes should mismatch between source and decode");
            assert!(
                matches!(
                    &error,
                    MotionArtifactError::Encoder(message)
                        if message.contains("decoded frame hashes do not match the PNG frame sequence")
                ),
                "unexpected motion artifact error: {error:?}"
            );
        },
    );
}

#[test]
fn write_opaque_success_and_frame_count_guard() {
    let first = receipt("frame-000", 2, 1, &[255, 0, 0, 255, 0, 255, 0, 255]);
    let second = receipt("frame-001", 2, 1, &[0, 255, 0, 255, 255, 0, 0, 255]);
    let mut sequence = OpaqueMotionReceiptSequence::new();
    assert!(
        sequence
            .push("frame-000", OpaqueRootArtifactReceipt::from(first))
            .is_ok()
    );
    assert!(
        sequence
            .push("frame-001", OpaqueRootArtifactReceipt::from(second))
            .is_ok()
    );
    with_fake_ffmpeg("#dimensions 0:2x1", |output| {
        let artifact = MotionArtifactWriter::new()
            .write_opaque(&sequence, output)
            .expect("opaque motion should pass");
        assert_eq!(artifact.manifest().frame_count, 2);
    });

    let empty = OpaqueMotionReceiptSequence::new();
    assert!(matches!(
        MotionArtifactWriter::new().write_opaque(&empty, std::env::temp_dir().as_path()),
        Err(MotionArtifactError::EmptySequence)
    ));

    let one = receipt("frame-000", 2, 1, &[255, 0, 0, 255, 0, 255, 0, 255]);
    assert!(matches!(
        MotionArtifactWriter::new().write_full_root(
            std::slice::from_ref(&one),
            std::env::temp_dir().as_path(),
            MotionArtifactSettings::new(2, 2, 1),
        ),
        Err(MotionArtifactError::FrameCount {
            expected: 2,
            actual: 1
        })
    ));
}

#[test]
fn write_rejects_invalid_decode_evidence() {
    let frame = receipt("frame-000", 2, 1, &[255, 0, 0, 255, 0, 255, 0, 255]);
    with_fake_ffmpeg("#dimensions 0:1x1", |output| {
        let error = MotionArtifactWriter::new()
            .write(
                std::slice::from_ref(&frame),
                output,
                MotionArtifactSettings::new(1, 2, 1),
            )
            .expect_err("dimension mismatch should reject");
        assert!(matches!(error, MotionArtifactError::Encoder(_)));
    });
}
