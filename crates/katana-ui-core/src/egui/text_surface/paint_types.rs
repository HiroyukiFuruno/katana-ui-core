use crate::render_model::{RGBA_CHANNEL_COUNT, UiRect};

use crate::theme::FontToken;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextSurfaceRasterStyle {
    pub font: FontToken,
    pub fallback_color_rgba: [u8; RGBA_CHANNEL_COUNT],
    pub line_height_px: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSurfaceAnnotationPaint {
    pub visual_role: String,
    pub color_rgba: [u8; RGBA_CHANNEL_COUNT],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSurfaceGutterPaint {
    pub visual_role: String,
    pub foreground_rgba: [u8; RGBA_CHANNEL_COUNT],
    pub background_rgba: Option<[u8; RGBA_CHANNEL_COUNT]>,
    pub active_background_rgba: Option<[u8; RGBA_CHANNEL_COUNT]>,
    pub hovered_background_rgba: Option<[u8; RGBA_CHANNEL_COUNT]>,
    pub active_foreground_rgba: Option<[u8; RGBA_CHANNEL_COUNT]>,
    pub hovered_foreground_rgba: Option<[u8; RGBA_CHANNEL_COUNT]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSurfacePaintStyle {
    pub background_rgba: [u8; RGBA_CHANNEL_COUNT],
    pub gutter_background_rgba: [u8; RGBA_CHANNEL_COUNT],
    pub gutter_paints: Vec<TextSurfaceGutterPaint>,
    pub selection_rgba: [u8; RGBA_CHANNEL_COUNT],
    pub preedit_rgba: [u8; RGBA_CHANNEL_COUNT],
    pub caret_rgba: [u8; RGBA_CHANNEL_COUNT],
    pub annotation_paints: Vec<TextSurfaceAnnotationPaint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EguiTextSurfaceDrawLayer {
    Background,
    Gutter,
    Selection,
    Preedit,
    Annotation,
    PlaceholderTexture,
    TextTexture,
    Caret,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSurfacePaintTexture {
    pub identity: String,
    pub width: u32,
    pub height: u32,
    pub rgba_pixels: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextSurfacePaintOperationKind {
    Fill {
        bounds: UiRect,
        color_rgba: [u8; RGBA_CHANNEL_COUNT],
    },
    Texture {
        bounds: UiRect,
        texture: TextSurfacePaintTexture,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSurfacePaintOperation {
    pub layer: EguiTextSurfaceDrawLayer,
    pub clip_bounds: UiRect,
    pub kind: TextSurfacePaintOperationKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSurfacePaintPlan {
    pub surface_bounds: UiRect,
    pub viewport_bounds: UiRect,
    pub operations: Vec<TextSurfacePaintOperation>,
}

#[cfg(test)]
#[path = "paint_types/tests.rs"]
mod tests;

#[path = "paint_types/surface_text_paint.rs"]
mod surface_text_paint;
