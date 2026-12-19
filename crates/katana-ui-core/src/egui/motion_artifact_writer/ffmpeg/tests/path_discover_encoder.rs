use super::*;

impl PathEnvGuard {
    pub(super) fn with_root(root: &std::path::Path) -> Self {
        let saved = std::env::var_os("PATH");
        let original = saved.as_ref().expect("test process must define PATH");
        let replacement = std::env::join_paths(
            std::iter::once(root.to_path_buf()).chain(std::env::split_paths(original)),
        )
        .expect("path join should build");
        /* SAFETY: the tests isolate PATH within a single test process and restore it in Drop. */
        unsafe { std::env::set_var("PATH", replacement) };
        Self { saved }
    }
}

impl Drop for PathEnvGuard {
    fn drop(&mut self) {
        if let Some(path) = self.saved.take() {
            /* SAFETY: restore the captured PATH value in test cleanup. */
            unsafe { std::env::set_var("PATH", path) };
        }
    }
}

#[cfg(unix)]
pub(super) fn write_self_disabling_script(root: &std::path::Path, body: &str) -> PathBuf {
    let path = root.join("ffmpeg");
    let body = format!("#!/bin/sh\n{body}\n");
    std::fs::write(&path, body).expect("script should write");
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
        .expect("script should be executable");
    path
}

#[test]
fn rejects_empty_version_output() {
    let spec = FakeFfmpegSpec {
        version: None,
        ..FakeFfmpegSpec::default()
    };
    let script = install(&tempfile_dir("motion-ffmpeg-empty"), &spec);
    assert!(matches!(
        Ffmpeg::discover_at(&script),
        Err(MotionArtifactError::Encoder(_))
    ));
}

#[test]
fn discover_parses_encoder_and_muxer_lines() {
    let dir = tempfile_dir("motion-ffmpeg-discover");
    let script = install(&dir, &FakeFfmpegSpec::default());
    let ffmpeg = Ffmpeg::discover_at(&script).expect("discover should pass");
    assert_eq!(ffmpeg.version, "ffmpeg version 1.0");
}

#[test]
fn discover_rejects_encoder_and_muxer_failures() {
    let cases = [
        FakeFfmpegSpec {
            encoder_status: 1,
            ..FakeFfmpegSpec::default()
        },
        FakeFfmpegSpec {
            encoder: None,
            ..FakeFfmpegSpec::default()
        },
        FakeFfmpegSpec {
            muxer_status: 1,
            ..FakeFfmpegSpec::default()
        },
        FakeFfmpegSpec {
            muxer: None,
            ..FakeFfmpegSpec::default()
        },
    ];
    let expected = [
        super::super::DEFAULT_ENCODER,
        "required video encoder",
        super::super::DEFAULT_MUXER,
        "required video muxer",
    ];
    for (index, spec) in cases.iter().enumerate() {
        let script = install(
            &tempfile_dir(&format!("motion-ffmpeg-discovery-failure-{index}")),
            spec,
        );
        let error = Ffmpeg::discover_at(&script).expect_err("discovery must fail");
        assert!(
            error.to_string().contains(expected[index]),
            "case {index}: {error}"
        );
    }
}

#[cfg(unix)]
#[test]
fn discover_reports_process_launch_failures_after_version_and_encoder_queries() {
    let version_dir = tempfile_dir("motion-ffmpeg-version-launch");
    let version_script =
        write_self_disabling_script(&version_dir, "echo version\nchmod -x \"$0\"\nexit 0");
    assert!(matches!(
        Ffmpeg::discover_at(&version_script),
        Err(MotionArtifactError::Encoder(_))
    ));

    let encoder_dir = tempfile_dir("motion-ffmpeg-encoder-launch");
    let encoder_script = write_self_disabling_script(
        &encoder_dir,
        &format!(
            "if [ \"$1\" = \"-version\" ]; then echo version; exit 0; fi\necho ' V.... {}'\nchmod -x \"$0\"\nexit 0",
            super::super::DEFAULT_ENCODER
        ),
    );
    assert!(matches!(
        Ffmpeg::discover_at(&encoder_script),
        Err(MotionArtifactError::Encoder(_))
    ));
}

#[test]
fn discover_uses_path_lookup() {
    let _guard = super::super::super::TEST_ENV_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = tempfile_dir("motion-ffmpeg-path-discover");
    let _script = install(&root, &FakeFfmpegSpec::default());
    let _path_guard = PathEnvGuard::with_root(root.as_path());
    Ffmpeg::discover().expect("PATH lookup should discover the fake encoder");
}

#[test]
fn find_executable_discovers_from_temp_path() {
    let _guard = super::super::super::TEST_ENV_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = tempfile_dir("motion-ffmpeg-exec");
    let _script = install(&root, &FakeFfmpegSpec::default());
    let _path_guard = PathEnvGuard::with_root(root.as_path());
    let found = super::super::find_executable("ffmpeg").expect("ffmpeg should be discovered");
    let expected_name = format!("ffmpeg{}", std::env::consts::EXE_SUFFIX);
    assert_eq!(
        found.file_name().and_then(std::ffi::OsStr::to_str),
        Some(expected_name.as_str())
    );
    drop(_path_guard);
}

pub(super) fn tempfile_dir(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("kuc-motion-{label}-{}", std::process::id()));
    std::fs::create_dir_all(&path).expect("dir should create");
    path
}
