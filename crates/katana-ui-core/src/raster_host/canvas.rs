use super::canvas_clip::CanvasClip;

use super::canvas_color::blend_color;

pub use super::canvas_model::Canvas;

use super::canvas_model::CanvasImageSurfaceExtentMode;

const RECT_BORDER_WIDTH: usize = 1;

#[path = "canvas/logical_factor_scale.rs"]
mod logical_factor_scale;

#[path = "canvas/rect_blend_logical.rs"]
mod rect_blend_logical;
