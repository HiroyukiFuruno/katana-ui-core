use super::{UiImageSurfaceTransform, UiRect};

use serde::{Deserialize, Serialize};

use std::fmt;

const RGBA_BYTES_PER_PIXEL: usize = 4;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiImageSurfaceFit {
    Original,
    #[default]
    Contain,
    Cover,
    Stretch,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiImageSurfaceHighlight {
    pub rect: UiRect,
    pub current: bool,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiImageSurfaceValidationError {
    EmptyFingerprint,
    ZeroExtent,
    RgbaLengthOverflow { width: u32, height: u32 },
    RgbaLengthMismatch { expected: usize, actual: usize },
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiImageSurfaceProps {
    pub fingerprint: String,
    pub width: u32,
    pub height: u32,
    pub display_width: u32,
    pub display_height: u32,
    pub display_width_milli: u32,
    pub display_height_milli: u32,
    pub rgba: Vec<u8>,
    pub content_scale: u32,
    pub fit: UiImageSurfaceFit,
    pub accessibility_label: String,
    pub selection_text: String,
    pub highlight_rects: Vec<UiImageSurfaceHighlight>,
    pub transform: UiImageSurfaceTransform,
}

const DISPLAY_SIZE_MILLI: u32 = 1000;

fn expected_rgba_len(width: u32, height: u32) -> Result<usize, UiImageSurfaceValidationError> {
    let bytes = u64::from(width)
        .checked_mul(u64::from(height))
        .and_then(|pixels| pixels.checked_mul(RGBA_BYTES_PER_PIXEL as u64))
        .ok_or(UiImageSurfaceValidationError::RgbaLengthOverflow { width, height })?;
    #[cfg(target_pointer_width = "32")]
    {
        usize::try_from(bytes)
            .map_err(|_| UiImageSurfaceValidationError::RgbaLengthOverflow { width, height })
    }
    #[cfg(target_pointer_width = "64")]
    {
        Ok(bytes as usize)
    }
}

#[path = "image_surface_props/image_surface_ui.rs"]
mod image_surface_ui;
