use super::STAGE_DIMENSIONS_PREFIX;

use super::{Ffmpeg, MotionArtifactSettings, discover_version, parse_framemd5_dimensions};

use crate::egui::motion_artifact_writer::error::MotionArtifactError;

use crate::egui::motion_artifact_writer::fake_ffmpeg::{FakeFfmpegSpec, install};

use crate::egui::system::ProcessService;

use std::path::PathBuf;

#[cfg(unix)]
use std::process::Output;

#[derive(Default)]
struct PathEnvGuard {
    saved: Option<std::ffi::OsString>,
}

#[cfg(unix)]
#[test]
fn parse_framemd5_dimensions_rejects_invalid_prefix_or_values() {
    assert!(super::parse_framemd5_dimensions("no prefix").is_err());
    assert!(super::parse_framemd5_dimensions(&format!("{STAGE_DIMENSIONS_PREFIX}2x"),).is_err());
    assert!(super::parse_framemd5_dimensions(&format!("{STAGE_DIMENSIONS_PREFIX}x10"),).is_err());
}

#[test]
fn decode_requires_dimensions_prefix() {
    let dir = tempfile_dir("motion-ffmpeg-decode");
    let spec = FakeFfmpegSpec {
        dimensions: None,
        ..FakeFfmpegSpec::default()
    };
    let script = install(&dir, &spec);
    let ffmpeg = Ffmpeg::discover_at(&script).expect("discovery should pass");
    let err = ffmpeg
        .decode(&dir.join("missing.mp4"))
        .expect_err("decode missing dimensions should fail");
    assert!(matches!(err, MotionArtifactError::Encoder(_)));
}

#[test]
fn encode_and_decode_happy_path() {
    let dir = tempfile_dir("motion-ffmpeg-encode");
    let script = install(&dir, &FakeFfmpegSpec::default());
    let ffmpeg = Ffmpeg::discover_at(&script).expect("discover should pass");
    let mp4_path = dir.join("motion.mp4");
    ffmpeg
        .encode(&mp4_path, &dir, 2, MotionArtifactSettings::new(2, 2, 1))
        .expect("fake encode should write mp4");
    let evidence = ffmpeg
        .decode(&mp4_path)
        .expect("decode should parse fake framemd5");
    assert_eq!(evidence.frame_hashes.len(), 2);
    assert_eq!(evidence.width, 2);
    assert_eq!(evidence.height, 1);
}

#[test]
fn parse_framemd5_dimensions_from_text() {
    let parsed =
        parse_framemd5_dimensions(&format!("{STAGE_DIMENSIONS_PREFIX}2x1\n")).expect("parse");
    assert_eq!(parsed, (2, 1));
    assert!(parse_framemd5_dimensions("no-dim\n").is_err());
}

#[test]
fn parse_framemd5_hash_rejects_invalid_value() {
    assert!(super::parse_framemd5_hash("invalid").is_err());
    assert!(super::parse_framemd5_hash("0, 0, 0, 1, 6, 0123456789abc").is_err());
    let error = super::parse_framemd5_hash("0, 0, 0, 1, 6, zz0123456789abcdef0123456789abcdef")
        .expect_err("non-hex frame hash must fail closed");
    assert!(
        error
            .to_string()
            .contains("decoder emitted an invalid frame hash")
    );
}

#[test]
fn discover_version_fails_for_non_zero_exit() {
    let dir = tempfile_dir("motion-ffmpeg-version-status");
    let spec = FakeFfmpegSpec {
        version_status: 1,
        ..FakeFfmpegSpec::default()
    };
    let executable = install(&dir, &spec);
    let service = ProcessService;
    let error = discover_version(&executable, &service).expect_err("version must fail");
    assert!(error.to_string().contains("ffmpeg version 1.0"), "{error}");
}

#[path = "tests/path_discover_encoder.rs"]
mod path_discover_encoder;
use path_discover_encoder::tempfile_dir;

#[path = "tests/process_when_detail.rs"]
mod process_when_detail;
