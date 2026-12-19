use super::*;

#[cfg(unix)]
#[test]
fn fake_encoders_keep_separate_specs() {
    use std::os::unix::fs::MetadataExt;

    let first = install(
        &tempfile_dir("fake-encoder-inode-a"),
        &FakeFfmpegSpec::default(),
    );
    let second = install(
        &tempfile_dir("fake-encoder-inode-b"),
        &FakeFfmpegSpec {
            version: Some("ffmpeg version second".into()),
            ..FakeFfmpegSpec::default()
        },
    );
    let first_metadata = std::fs::metadata(&first).expect("first executable metadata");
    let second_metadata = std::fs::metadata(&second).expect("second executable metadata");
    #[cfg(target_os = "linux")]
    assert_eq!(
        (first_metadata.dev(), first_metadata.ino()),
        (second_metadata.dev(), second_metadata.ino())
    );
    #[cfg(not(target_os = "linux"))]
    assert_ne!(
        (first_metadata.dev(), first_metadata.ino()),
        (second_metadata.dev(), second_metadata.ino())
    );
    assert_eq!(
        Ffmpeg::discover_at(&first).expect("first fake").version,
        "ffmpeg version 1.0"
    );
    assert_eq!(
        Ffmpeg::discover_at(&second).expect("second fake").version,
        "ffmpeg version second"
    );
}

#[test]
fn fake_encoders_can_be_installed_and_executed_concurrently() {
    std::thread::scope(|scope| {
        for index in 0..4 {
            scope.spawn(move || {
                let root = tempfile_dir(&format!("parallel-fake-encoder-{index}"));
                for _ in 0..8 {
                    let executable = install(&root, &FakeFfmpegSpec::default());
                    let ffmpeg = Ffmpeg::discover_at(&executable)
                        .expect("concurrent fake encoder should run");
                    assert_eq!(ffmpeg.version, "ffmpeg version 1.0");
                }
            });
        }
    });
}

#[test]
fn find_executable_returns_none_for_missing_binary() {
    let original = super::super::find_executable("definitely-not-a-motion-test-binary");
    assert!(original.is_none());
}

#[test]
fn executable_names_include_the_platform_suffix_when_present() {
    assert_eq!(super::super::executable_names("ffmpeg", ""), ["ffmpeg"]);
    assert_eq!(
        super::super::executable_names("ffmpeg", ".exe"),
        ["ffmpeg", "ffmpeg.exe"]
    );
}

#[cfg(unix)]
#[test]
fn process_detail_prefers_stderr_if_present() {
    let status = std::process::Command::new("/bin/sh")
        .args(["-c", "exit 1"])
        .output()
        .expect("process should fail")
        .status;
    let output = Output {
        status,
        stdout: b"stdout message".to_vec(),
        stderr: b"stderr message".to_vec(),
    };
    assert_eq!(super::super::process_detail(&output), "stderr message");
}

#[cfg(unix)]
#[test]
fn process_detail_falls_back_to_stdout_when_stderr_is_empty() {
    let status = std::process::Command::new("/bin/sh")
        .args(["-c", "exit 1"])
        .output()
        .expect("process should fail")
        .status;
    let output = Output {
        status,
        stdout: b"stdout message".to_vec(),
        stderr: vec![],
    };
    assert_eq!(super::super::process_detail(&output), "stdout message");
}

#[cfg(unix)]
#[test]
fn process_detail_reports_exit_status_when_output_is_empty() {
    let output = std::process::Command::new("/bin/sh")
        .args(["-c", "exit 7"])
        .output()
        .expect("process should run");
    assert_eq!(
        super::super::process_detail(&output),
        output.status.to_string()
    );
    assert!(!super::super::process_detail(&output).is_empty());
}

#[test]
fn encode_and_decode_report_launch_and_process_failures() {
    let dir = tempfile_dir("motion-ffmpeg-process-failures");
    let missing = Ffmpeg {
        path: dir.join("missing-ffmpeg"),
        version: "missing".into(),
    };
    assert!(
        missing
            .encode(
                &dir.join("missing.mp4"),
                &dir,
                1,
                MotionArtifactSettings::new(1, 1, 1),
            )
            .is_err()
    );
    assert!(missing.decode(&dir.join("missing.mp4")).is_err());

    let spec = FakeFfmpegSpec {
        encode_status: 1,
        frame_status: 1,
        ..FakeFfmpegSpec::default()
    };
    let failing_script = install(&dir, &spec);
    let failing = Ffmpeg {
        path: failing_script,
        version: "failing".into(),
    };
    assert!(
        failing
            .encode(
                &dir.join("failed.mp4"),
                &dir,
                1,
                MotionArtifactSettings::new(1, 1, 1),
            )
            .is_err()
    );
    assert!(failing.decode(&dir.join("failed.mp4")).is_err());
}
