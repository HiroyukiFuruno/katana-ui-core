use crate::text_raster::model::{
    PlatformTextGraphemeBounds, PlatformTextRasterError, RGBA_CHANNEL_COUNT, TRANSPARENT_RGBA,
};

use cosmic_text::{BorrowedWithFontSystem, Buffer, Color, SwashCache};

use std::collections::BTreeMap;

use unicode_segmentation::UnicodeSegmentation;

use super::{
    MAX_RASTER_DIMENSION, MAX_RASTER_PIXELS, MIN_GRAPHEME_COUNT, MIN_GRAPHEME_EXTENT_PX,
    MIN_RASTER_DIMENSION, OPAQUE_COLOR_CHANNEL, metrics::line_offsets,
};

pub(super) fn raster_extent(
    bounds: &[PlatformTextGraphemeBounds],
    scale: f32,
) -> Result<(usize, usize), PlatformTextRasterError> {
    let width = bounds
        .iter()
        .map(|bounds| bounds.x + bounds.width)
        .fold(MIN_RASTER_DIMENSION, f32::max);
    let height = bounds
        .iter()
        .map(|bounds| bounds.y + bounds.height)
        .fold(MIN_RASTER_DIMENSION, f32::max);
    let width = raster_dimension(width * scale)?;
    let height = raster_dimension(height * scale)?;
    /* WHY: Both dimensions were bounded above before this multiplication, so
     * it is representable on every supported desktop target. */
    let pixels = width * height;
    if pixels > MAX_RASTER_PIXELS {
        return Err(PlatformTextRasterError::RasterTooLarge {
            width,
            height,
            max_pixels: MAX_RASTER_PIXELS,
        });
    }
    Ok((width, height))
}

fn raster_dimension(value: f32) -> Result<usize, PlatformTextRasterError> {
    if !value.is_finite() {
        return Err(PlatformTextRasterError::NonFiniteLayoutExtent);
    }
    let dimension = value.ceil().max(MIN_RASTER_DIMENSION) as usize;
    if dimension > MAX_RASTER_DIMENSION {
        return Err(PlatformTextRasterError::RasterTooLarge {
            width: dimension,
            height: dimension,
            max_pixels: MAX_RASTER_PIXELS,
        });
    }
    Ok(dimension)
}

#[cfg(test)]
#[path = "raster_tests.rs"]
mod tests;

#[path = "raster/bounds_collect_grapheme.rs"]
mod bounds_collect_grapheme;
#[cfg(test)]
use bounds_collect_grapheme::{add_hard_break_bounds, merge_bounds};
pub(super) use bounds_collect_grapheme::{collect_grapheme_bounds, collect_pixels};
