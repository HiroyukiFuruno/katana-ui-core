use image::{GenericImageView, ImageDecoder, RgbaImage};

use super::super::error::MotionArtifactError;

pub(super) fn decode_receipt_png(
    receipt: &crate::egui::FullRootArtifact,
    bytes: &[u8],
) -> Result<RgbaImage, MotionArtifactError> {
    let decoder =
        image::codecs::png::PngDecoder::new(std::io::Cursor::new(bytes)).map_err(|error| {
            MotionArtifactError::InvalidPng {
                path: receipt.png_path().to_path_buf(),
                reason: error.to_string(),
            }
        })?;
    if decoder.color_type() != image::ColorType::Rgba8 {
        return Err(MotionArtifactError::InvalidPng {
            path: receipt.png_path().to_path_buf(),
            reason: "PNG color type is not RGBA8".into(),
        });
    }
    let image =
        image::load_from_memory_with_format(bytes, image::ImageFormat::Png).map_err(|error| {
            MotionArtifactError::InvalidPng {
                path: receipt.png_path().to_path_buf(),
                reason: error.to_string(),
            }
        })?;
    if image.dimensions() != (receipt.width(), receipt.height()) {
        return Err(MotionArtifactError::WrongDimensions {
            path: receipt.png_path().to_path_buf(),
            expected: (receipt.width(), receipt.height()),
            actual: image.dimensions(),
        });
    }
    let rgba = image.to_rgba8();
    if rgba.pixels().all(|pixel| pixel.0 == [0, 0, 0, 0]) {
        return Err(MotionArtifactError::EmptyPixels(
            receipt.png_path().to_path_buf(),
        ));
    }
    Ok(rgba)
}
