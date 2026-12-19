use super::*;

#[test]
fn variable_viewport_writer_rejects_late_public_artifact_collisions() {
    let _lock = super::super::super::TEST_ENV_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);

    for target_name in [
        VARIABLE_VIEWPORT_GIF_FILENAME,
        VARIABLE_VIEWPORT_MP4_FILENAME,
        VARIABLE_VIEWPORT_MANIFEST_FILENAME,
    ] {
        let root = temp_dir(&format!("late-public-{target_name}"));
        let source = root.join("source");
        let output = root.join("output");
        let ffmpeg = root.join("bin");
        std::fs::create_dir_all(&source).expect("source directory should create");
        let target = output.join(target_name);
        install(
            &ffmpeg,
            &FakeFfmpegSpec {
                dimensions: Some("#dimensions 0:2x2".to_owned()),
                late_output: Some(target.display().to_string()),
                ..FakeFfmpegSpec::default()
            },
        );
        let _path = PathEnvGuard::prepend(&ffmpeg);
        let sequence = variable_sequence(&source);

        assert_eq!(
            MotionArtifactWriter::new().write_opaque_variable_viewport(&sequence, &output),
            Err(VariableViewportMotionArtifactError::OccupiedOutputTarget {
                path: target.clone(),
            })
        );
        assert_eq!(
            std::fs::read(&target).expect("late target should remain readable"),
            b"late public output"
        );
        assert!(load_receipts(sequence.receipts()).is_ok());
    }
}

#[test]
fn variable_viewport_writer_preserves_receipts_in_overlapping_staging_directory() {
    let root = temp_dir("overlapping-staging-directory");
    let output = root.join("output");
    let staging = output.join(VARIABLE_VIEWPORT_STAGING_DIRECTORY);
    std::fs::create_dir_all(&staging).expect("staging directory should create");
    let sequence = variable_sequence(&staging);
    let input = sequence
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
        .collect::<Vec<_>>();

    let error = MotionArtifactWriter::new()
        .write_opaque_variable_viewport(&sequence, &output)
        .expect_err("overlapping staging directory must reject before writing");
    assert_eq!(
        error,
        VariableViewportMotionArtifactError::OccupiedOutputTarget { path: staging }
    );
    for (png_path, png, manifest_path, manifest) in input {
        assert_eq!(
            std::fs::read(png_path).expect("source PNG should remain readable"),
            png
        );
        assert_eq!(
            std::fs::read(manifest_path).expect("source provenance should remain readable"),
            manifest
        );
    }
    assert!(load_receipts(sequence.receipts()).is_ok());
    for target in [
        VARIABLE_VIEWPORT_GIF_FILENAME,
        VARIABLE_VIEWPORT_MP4_FILENAME,
        VARIABLE_VIEWPORT_MANIFEST_FILENAME,
    ] {
        assert!(
            std::fs::symlink_metadata(output.join(target)).is_err(),
            "rejected export must not create {target}"
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn variable_viewport_writer_rejects_a_non_utf8_ffmpeg_executable_path() {
    use std::os::unix::ffi::OsStringExt;

    let _lock = super::super::super::TEST_ENV_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("non-utf8-ffmpeg-path");
    let source = root.join("source");
    let output = root.join("output");
    let ffmpeg = root.join(std::ffi::OsString::from_vec(vec![b'b', b'i', b'n', 0xff]));
    std::fs::create_dir_all(&source).expect("source directory should create");
    install(&ffmpeg, &FakeFfmpegSpec::default());
    let _path = PathEnvGuard::prepend(&ffmpeg);
    let sequence = variable_sequence(&source);

    assert!(matches!(
        MotionArtifactWriter::new().write_opaque_variable_viewport(&sequence, &output),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::InvalidSettings
        ))
    ));
    assert!(load_receipts(sequence.receipts()).is_ok());
    for target in [
        VARIABLE_VIEWPORT_GIF_FILENAME,
        VARIABLE_VIEWPORT_MP4_FILENAME,
        VARIABLE_VIEWPORT_MANIFEST_FILENAME,
    ] {
        assert!(
            std::fs::symlink_metadata(output.join(target)).is_err(),
            "non-UTF-8 ffmpeg must reject before public {target} publication"
        );
    }
}

#[test]
fn full_motion_contract_links_resize_ime_unicode_hit_test_and_accesskit() {
    use crate::egui::text_command_surface::{
        EguiTextCommandSurfaceRootFactory, FullTextCommandSurfaceMotionPlan,
        FullTextCommandSurfaceScenarioFactory, FullTextCommandSurfaceScenarioId,
    };

    let plan = FullTextCommandSurfaceMotionPlan::issue(
        FullTextCommandSurfaceMotionPlan::minimum_frame_count(),
    )
    .expect("complete KUC motion plan should issue");
    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::ResizeScrollIme)
        .expect("resize scenario should issue");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            scenario
                .into_lease()
                .expect("resize scenario lease should be available"),
        )
        .expect("resize scenario root should retain");
    let context = egui::Context::default();
    let artifact_root = temp_dir("full-motion-semantic-receipts");
    let sequence = capture_resize_motion_sequence(&plan, &mut root, &context, &artifact_root);
    assert_real_motion_semantics(&sequence);
}
