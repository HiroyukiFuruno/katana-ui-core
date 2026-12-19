use super::{
    DEFAULT_ENCODER, DEFAULT_MANIFEST_FILENAME, DEFAULT_MUXER, Delay, Ffmpeg, Frame,
    GIF_DELAY_DENOMINATOR_MS, GenericImageView, GifEncoder, ImageDecoder, LoadedFullRootFrames,
    MOTION_SCHEMA, MotionArtifact, MotionArtifactError, MotionArtifactManifest,
    MotionArtifactSettings, Path, RgbaImage, hash_sha256, io_error,
};

pub(super) fn decode_full_root_frame(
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

pub(super) fn verify_decoded_full_root_evidence(
    decoded: &super::super::ffmpeg::FrameEvidence,
    source: &super::super::ffmpeg::FrameEvidence,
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

pub(super) fn write_full_root_manifest(
    output_dir: &Path,
    settings: MotionArtifactSettings,
    frames: LoadedFullRootFrames,
    gif_path: std::path::PathBuf,
    mp4_path: std::path::PathBuf,
    ffmpeg: Ffmpeg,
    source: super::super::ffmpeg::FrameEvidence,
    decoded: super::super::ffmpeg::FrameEvidence,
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

pub(in super::super) fn json_error(error: serde_json::Error) -> MotionArtifactError {
    MotionArtifactError::Json(error.to_string())
}

pub(in super::super) fn write_gif(
    images: &[RgbaImage],
    path: &Path,
    delay_ms: u32,
) -> std::io::Result<()> {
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
