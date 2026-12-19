use super::canvas_clip::CanvasClip;

use super::canvas_color::blend_color;

pub use super::canvas_model::Canvas;

use super::canvas_model::CanvasImageSurfaceExtentMode;

const RECT_BORDER_WIDTH: usize = 1;

#[cfg(test)]
mod tests;

#[path = "canvas/raster_scale_factor.rs"]
mod raster_scale_factor;

#[path = "canvas/rect_blend_logical.rs"]
mod rect_blend_logical;
