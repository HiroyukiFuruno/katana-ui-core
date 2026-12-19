use super::ArtifactCompositeError;

use super::artifact_compositor_geometry::{intersect, rect_edges};

use crate::render_model::UiRect;

pub(super) const RGBA_CHANNELS: usize = 4;

const GREEN_CHANNEL: usize = 1;

const BLUE_CHANNEL: usize = 2;

const ALPHA_CHANNEL: usize = 3;

const RGB_CHANNELS: usize = 3;

const OPAQUE_ALPHA: u32 = 255;

pub(super) trait TextureRef {
    fn identity(&self) -> &str;
    fn width(&self) -> u32;
    fn height(&self) -> u32;
    fn rgba_pixels(&self) -> &[u8];
}

fn nearest_texture_pixel<T: TextureRef>(
    texture: &T,
    bounds: UiRect,
    x: i32,
    y: i32,
) -> Result<[u8; RGBA_CHANNELS], ArtifactCompositeError> {
    let source_x = ((i64::from(x) - i64::from(bounds.x)) * i64::from(texture.width())
        / i64::from(bounds.width))
    .clamp(0, i64::from(texture.width() - 1)) as usize;
    let source_y = ((i64::from(y) - i64::from(bounds.y)) * i64::from(texture.height())
        / i64::from(bounds.height))
    .clamp(0, i64::from(texture.height() - 1)) as usize;
    let index = source_y
        .checked_mul(texture.width() as usize)
        .and_then(|value| value.checked_add(source_x))
        .and_then(|value| value.checked_mul(RGBA_CHANNELS))
        .ok_or(ArtifactCompositeError::Overflow {
            context: "indexing texture",
        })?;
    let end = index
        .checked_add(RGBA_CHANNELS)
        .ok_or(ArtifactCompositeError::Overflow {
            context: "sizing texture pixel range",
        })?;
    let pixels = texture.rgba_pixels().get(index..end).ok_or_else(|| {
        ArtifactCompositeError::TexturePixelRange {
            identity: texture.identity().to_owned(),
            start: index,
            end,
            actual: texture.rgba_pixels().len(),
        }
    })?;
    Ok([
        pixels[0],
        pixels[GREEN_CHANNEL],
        pixels[BLUE_CHANNEL],
        pixels[ALPHA_CHANNEL],
    ])
}

#[cfg(test)]
#[path = "artifact_compositor_blend_tests.rs"]
mod tests;

#[path = "artifact_compositor_blend/fill_texture.rs"]
mod fill_texture;
#[cfg(test)]
use fill_texture::source_over;
pub(super) use fill_texture::{fill, rounded_fill, texture};
