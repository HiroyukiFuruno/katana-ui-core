use crate::egui::{FullRootArtifact, OpaqueMotionReceiptSequence};
use image::codecs::gif::GifEncoder;
use image::{Delay, Frame, GenericImageView, ImageDecoder, RgbaImage};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::Path;

use super::constants::{
    DEFAULT_ENCODER, DEFAULT_GIF_FILENAME, DEFAULT_MANIFEST_FILENAME, DEFAULT_MP4_FILENAME,
    DEFAULT_MUXER, GIF_DELAY_DENOMINATOR_MS, MOTION_SCHEMA,
};
use super::error::MotionArtifactError;
use super::ffmpeg::Ffmpeg;
use super::types::{
    MotionArtifact, MotionArtifactManifest, MotionArtifactSettings, MotionArtifactWriter,
};
use super::validation::{
    expected_stage_name, hash_sha256, io_error, validate_provenance, validate_settings,
};

struct LoadedFullRootFrames {
    images: Vec<RgbaImage>,
    root_hashes: Vec<String>,
    frame_sequence_sha256: String,
}

impl MotionArtifactWriter {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    pub fn write(
        &self,
        receipts: &[FullRootArtifact],
        output_dir: &Path,
        settings: MotionArtifactSettings,
    ) -> Result<MotionArtifact, MotionArtifactError> {
        self.write_full_root(receipts, output_dir, settings)
    }

    pub fn write_opaque(
        &self,
        sequence: &OpaqueMotionReceiptSequence,
        output_dir: &Path,
    ) -> Result<MotionArtifact, MotionArtifactError> {
        let receipts = sequence
            .receipts()
            .iter()
            .map(|receipt| receipt.artifact().clone())
            .collect::<Vec<_>>();
        let Some(first) = receipts.first() else {
            return Err(MotionArtifactError::EmptySequence);
        };
        let settings = MotionArtifactSettings::new(receipts.len(), first.width(), first.height());
        self.write_full_root(&receipts, output_dir, settings)
    }

    pub(crate) fn write_full_root(
        &self,
        receipts: &[FullRootArtifact],
        output_dir: &Path,
        settings: MotionArtifactSettings,
    ) -> Result<MotionArtifact, MotionArtifactError> {
        validate_full_root_input(receipts, settings)?;
        std::fs::create_dir_all(output_dir).map_err(io_error)?;
        let frames = load_full_root_frames(receipts, settings)?;
        let gif_path = output_dir.join(DEFAULT_GIF_FILENAME);
        write_gif(&frames.images, &gif_path, settings.fps_denominator).map_err(io_error)?;
        let mp4_path = output_dir.join(DEFAULT_MP4_FILENAME);
        let ffmpeg = Ffmpeg::discover()?;
        let source_evidence = ffmpeg.source_evidence(output_dir, frames.images.len(), settings)?;
        ffmpeg.encode(&mp4_path, output_dir, frames.images.len(), settings)?;
        let decoded_evidence = ffmpeg.decode(&mp4_path)?;
        verify_decoded_full_root_evidence(&decoded_evidence, &source_evidence, &frames, settings)?;
        write_full_root_manifest(
            output_dir,
            settings,
            frames,
            gif_path,
            mp4_path,
            ffmpeg,
            source_evidence,
            decoded_evidence,
        )
    }
}

fn validate_full_root_input(
    receipts: &[FullRootArtifact],
    settings: MotionArtifactSettings,
) -> Result<(), MotionArtifactError> {
    if receipts.is_empty() {
        return Err(MotionArtifactError::EmptySequence);
    }
    validate_settings(settings)?;
    if receipts.len() != settings.expected_frame_count {
        return Err(MotionArtifactError::FrameCount {
            expected: settings.expected_frame_count,
            actual: receipts.len(),
        });
    }
    Ok(())
}

fn load_full_root_frames(
    receipts: &[FullRootArtifact],
    settings: MotionArtifactSettings,
) -> Result<LoadedFullRootFrames, MotionArtifactError> {
    let mut stages = BTreeSet::<String>::new();
    let mut frames = LoadedFullRootFrames {
        images: Vec::with_capacity(receipts.len()),
        root_hashes: Vec::with_capacity(receipts.len()),
        frame_sequence_sha256: String::new(),
    };
    let mut frame_sequence = Sha256::new();
    frame_sequence.update((receipts.len() as u64).to_le_bytes());
    for (index, receipt) in receipts.iter().enumerate() {
        let (image, bytes) = load_full_root_frame(receipt, index, settings, &mut stages)?;
        frame_sequence.update((bytes.len() as u64).to_le_bytes());
        frame_sequence.update(&bytes);
        frames
            .root_hashes
            .push(receipt.root_record_hash().to_owned());
        frames.images.push(image);
    }
    frames.frame_sequence_sha256 = hex::encode(frame_sequence.finalize());
    Ok(frames)
}

fn load_full_root_frame(
    receipt: &FullRootArtifact,
    index: usize,
    settings: MotionArtifactSettings,
    stages: &mut BTreeSet<String>,
) -> Result<(RgbaImage, Vec<u8>), MotionArtifactError> {
    if !stages.insert(receipt.stage_id().to_owned()) {
        return Err(MotionArtifactError::DuplicateStage(
            receipt.stage_id().to_owned(),
        ));
    }
    let expected_stage = expected_stage_name(index);
    if receipt.stage_id() != expected_stage {
        return Err(MotionArtifactError::StaleStage {
            expected: expected_stage,
            actual: receipt.stage_id().to_owned(),
        });
    }
    let png = receipt.png_path();
    if !png.is_file() {
        return Err(MotionArtifactError::MissingPng(png.to_path_buf()));
    }
    if !receipt.manifest_path().is_file() {
        return Err(MotionArtifactError::MissingProvenance(
            receipt.manifest_path().to_path_buf(),
        ));
    }
    let bytes = std::fs::read(png).map_err(io_error)?;
    if hash_sha256(&bytes) != receipt.png_sha256() {
        return Err(MotionArtifactError::BadPngSha {
            path: png.to_path_buf(),
        });
    }
    validate_provenance(receipt)?;
    decode_full_root_frame(png, &bytes, settings).map(|image| (image, bytes))
}

fn decode_full_root_frame(
    png: &Path,
    bytes: &[u8],
    settings: MotionArtifactSettings,
) -> Result<RgbaImage, MotionArtifactError> {
    let decoder =
        image::codecs::png::PngDecoder::new(std::io::Cursor::new(bytes)).map_err(|error| {
            MotionArtifactError::InvalidPng {
                path: png.to_path_buf(),
                reason: error.to_string(),
            }
        })?;
    if decoder.color_type() != image::ColorType::Rgba8 {
        return Err(MotionArtifactError::InvalidPng {
            path: png.to_path_buf(),
            reason: "PNG color type is not RGBA8".into(),
        });
    }
    let image =
        image::load_from_memory_with_format(bytes, image::ImageFormat::Png).map_err(|error| {
            MotionArtifactError::InvalidPng {
                path: png.to_path_buf(),
                reason: error.to_string(),
            }
        })?;
    if image.dimensions() != (settings.width, settings.height) {
        return Err(MotionArtifactError::WrongDimensions {
            path: png.to_path_buf(),
            expected: (settings.width, settings.height),
            actual: image.dimensions(),
        });
    }
    let rgba = image.to_rgba8();
    if rgba.pixels().all(|pixel| pixel.0 == [0, 0, 0, 0]) {
        return Err(MotionArtifactError::EmptyPixels(png.to_path_buf()));
    }
    Ok(rgba)
}

fn verify_decoded_full_root_evidence(
    decoded: &super::ffmpeg::FrameEvidence,
    source: &super::ffmpeg::FrameEvidence,
    frames: &LoadedFullRootFrames,
    settings: MotionArtifactSettings,
) -> Result<(), MotionArtifactError> {
    if decoded.frame_hashes.len() != frames.images.len()
        || decoded.width != settings.width
        || decoded.height != settings.height
    {
        return Err(MotionArtifactError::Encoder(format!(
            "decoded evidence mismatch: frames={}, dimensions={}x{}",
            decoded.frame_hashes.len(),
            decoded.width,
            decoded.height
        )));
    }
    if decoded.frame_hashes != source.frame_hashes {
        return Err(MotionArtifactError::Encoder(
            "decoded frame hashes do not match the PNG frame sequence".into(),
        ));
    }
    Ok(())
}

fn write_full_root_manifest(
    output_dir: &Path,
    settings: MotionArtifactSettings,
    frames: LoadedFullRootFrames,
    gif_path: std::path::PathBuf,
    mp4_path: std::path::PathBuf,
    ffmpeg: Ffmpeg,
    source: super::ffmpeg::FrameEvidence,
    decoded: super::ffmpeg::FrameEvidence,
) -> Result<MotionArtifact, MotionArtifactError> {
    let manifest_path = output_dir.join(DEFAULT_MANIFEST_FILENAME);
    let mut manifest = MotionArtifactManifest {
        schema: MOTION_SCHEMA,
        frame_count: frames.images.len(),
        width: settings.width,
        height: settings.height,
        frame_sequence_sha256: frames.frame_sequence_sha256,
        gif_path: gif_path.display().to_string(),
        gif_sha256: hash_sha256(&std::fs::read(&gif_path).map_err(io_error)?),
        mp4_path: mp4_path.display().to_string(),
        mp4_sha256: hash_sha256(&std::fs::read(&mp4_path).map_err(io_error)?),
        root_record_hashes: frames.root_hashes,
        ffmpeg_path: ffmpeg.path.display().to_string(),
        ffmpeg_version: ffmpeg.version,
        encoder: DEFAULT_ENCODER,
        muxer: DEFAULT_MUXER,
        decoded_frame_count: decoded.frame_hashes.len(),
        decoded_width: decoded.width,
        decoded_height: decoded.height,
        source_frame_hashes: source.frame_hashes,
        decoded_frame_hashes: decoded.frame_hashes,
        canonical_sha256: String::new(),
    };
    manifest.canonical_sha256 = hash_sha256(&serde_json::to_vec(&manifest).map_err(json_error)?);
    std::fs::write(
        &manifest_path,
        serde_json::to_vec_pretty(&manifest).map_err(json_error)?,
    )
    .map_err(io_error)?;
    Ok(MotionArtifact::from_parts(manifest, manifest_path))
}

pub(super) fn json_error(error: serde_json::Error) -> MotionArtifactError {
    MotionArtifactError::Json(error.to_string())
}

pub(super) fn write_gif(images: &[RgbaImage], path: &Path, delay_ms: u32) -> std::io::Result<()> {
    let file = std::fs::File::create(path)?;
    let mut encoder = GifEncoder::new(file);
    let frames = images
        .iter()
        .cloned()
        .map(|image| {
            Frame::from_parts(
                image,
                0,
                0,
                Delay::from_numer_denom_ms(delay_ms, GIF_DELAY_DENOMINATOR_MS),
            )
        })
        .collect::<Vec<_>>();
    encoder.encode_frames(frames).map_err(std::io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::egui::motion_artifact_writer::MotionArtifactError;
    use crate::egui::motion_artifact_writer::fake_ffmpeg::{FakeFfmpegSpec, install};
    use crate::egui::{FullRootArtifact, OpaqueMotionReceiptSequence, OpaqueRootArtifactReceipt};
    use image::ColorType;
    use image::ImageEncoder;
    use sha2::{Digest, Sha256};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEMP_DIR_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn json_serialization_errors_map_to_the_typed_motion_error() {
        let result = serde_json::from_slice::<serde_json::Value>(b"").map_err(json_error);
        assert!(matches!(result, Err(MotionArtifactError::Json(_))));
    }

    #[derive(Default)]
    struct PathEnvGuard {
        saved: Option<std::ffi::OsString>,
    }

    impl PathEnvGuard {
        fn with_root(root: &std::path::Path) -> Self {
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

    fn sha256(bytes: &[u8]) -> String {
        hex::encode(Sha256::digest(bytes))
    }

    fn receipt(stage: &str, width: u32, height: u32, rgba: &[u8]) -> FullRootArtifact {
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png)
            .write_image(rgba, width, height, ColorType::Rgba8.into())
            .expect("test png encode");
        let dir = tempfile_dir("motion-process");
        let png_path = dir.join(format!("{stage}.png"));
        let manifest_path = dir.join(format!("{stage}.manifest.json"));
        std::fs::write(&png_path, &png).expect("test png write");
        let record_hash = format!("record-{stage}");
        let pixel_hash = sha256(rgba);
        let manifest = serde_json::json!({
            "width": width,
            "height": height,
            "root_record_hash": record_hash,
            "pixel_hash": pixel_hash,
            "png_sha256": sha256(&png),
        });
        std::fs::write(
            &manifest_path,
            serde_json::to_vec(&manifest).expect("manifest encode"),
        )
        .expect("manifest write");
        FullRootArtifact::from_test_parts(
            stage.to_owned(),
            png_path,
            manifest_path,
            width,
            height,
            record_hash,
            pixel_hash,
            sha256(&png),
        )
    }

    fn receipt_from_png(stage: &str, width: u32, height: u32, png: &[u8]) -> FullRootArtifact {
        let dir = tempfile_dir(stage);
        let png_path = dir.join(format!("{stage}.png"));
        let manifest_path = dir.join(format!("{stage}.manifest.json"));
        std::fs::write(&png_path, png).expect("test png write");
        let record_hash = format!("record-{stage}");
        let pixel_hash = "opaque-pixel-hash".to_owned();
        let png_sha = sha256(png);
        let manifest = serde_json::json!({
            "width": width,
            "height": height,
            "root_record_hash": record_hash,
            "pixel_hash": pixel_hash,
            "png_sha256": png_sha,
        });
        std::fs::write(
            &manifest_path,
            serde_json::to_vec(&manifest).expect("manifest encode"),
        )
        .expect("manifest write");
        FullRootArtifact::from_test_parts(
            stage.to_owned(),
            png_path,
            manifest_path,
            width,
            height,
            record_hash,
            pixel_hash,
            png_sha,
        )
    }

    fn with_fake_ffmpeg<R>(decode_dimensions: &str, test: impl FnOnce(&std::path::Path) -> R) -> R {
        let _guard = super::super::TEST_ENV_LOCK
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

    fn with_fake_ffmpeg_hash_series(
        source_hashes: &[&str],
        decoded_hashes: &[&str],
        test: impl FnOnce(&std::path::Path),
    ) {
        let _guard = super::super::TEST_ENV_LOCK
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
    fn write_success_generates_motion_artifact() {
        let first = receipt("frame-000", 2, 1, &[255, 0, 0, 255, 0, 255, 0, 255]);
        let second = receipt("frame-001", 2, 1, &[0, 255, 0, 255, 255, 0, 0, 255]);
        with_fake_ffmpeg("#dimensions 0:2x1", |output| {
            let artifact = MotionArtifactWriter::new()
                .write(
                    &[first.clone(), second.clone()],
                    output,
                    MotionArtifactSettings::new(2, 2, 1),
                )
                .expect("motion write should pass");
            assert_eq!(artifact.manifest().frame_count, 2);
            assert_eq!(artifact.manifest().decoded_frame_count, 2);
            assert_eq!(artifact.manifest().decoded_width, 2);
            assert_eq!(artifact.manifest().decoded_height, 1);
            assert!(artifact.manifest_path().is_file());
        });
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

    #[test]
    fn write_rejects_invalid_and_non_rgba_png_payloads() {
        let invalid = receipt_from_png("frame-000", 1, 1, b"not-a-png");
        let output = tempfile_dir("motion-invalid-png-output");
        assert!(matches!(
            MotionArtifactWriter::new().write_full_root(
                std::slice::from_ref(&invalid),
                &output,
                MotionArtifactSettings::new(1, 1, 1),
            ),
            Err(MotionArtifactError::InvalidPng { .. })
        ));

        let mut rgb_png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut rgb_png)
            .write_image(&[255, 0, 0], 1, 1, ColorType::Rgb8.into())
            .expect("RGB test png encode");
        let rgb = receipt_from_png("frame-000", 1, 1, &rgb_png);
        assert!(matches!(
            MotionArtifactWriter::new().write_full_root(
                std::slice::from_ref(&rgb),
                &output,
                MotionArtifactSettings::new(1, 1, 1),
            ),
            Err(MotionArtifactError::InvalidPng { .. })
        ));

        let mut corrupt_rgba_png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut corrupt_rgba_png)
            .write_image(&[255, 0, 0, 255], 1, 1, ColorType::Rgba8.into())
            .expect("RGBA test png encode");
        let idat = corrupt_rgba_png
            .windows(4)
            .position(|window| window == b"IDAT")
            .expect("encoded PNG contains IDAT");
        corrupt_rgba_png[idat + 4] ^= 0xff;
        let corrupt = receipt_from_png("frame-000", 1, 1, &corrupt_rgba_png);
        assert!(matches!(
            MotionArtifactWriter::new().write_full_root(
                std::slice::from_ref(&corrupt),
                &output,
                MotionArtifactSettings::new(1, 1, 1),
            ),
            Err(MotionArtifactError::InvalidPng { .. })
        ));
    }

    fn tempfile_dir(label: &str) -> PathBuf {
        let sequence = TEMP_DIR_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "kuc-motion-process-{}-{}-{}",
            label,
            std::process::id(),
            sequence
        ));
        std::fs::create_dir_all(&path).expect("temp directory should create");
        path
    }
}
