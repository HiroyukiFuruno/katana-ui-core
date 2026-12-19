use super::{RGBA_ALPHA_INDEX, RGBA_CHANNEL_COUNT};

use crate::text_raster::catalog_types::PlatformColorEmojiFaceRecord;

use sha2::{Digest, Sha256};

use unicode_segmentation::UnicodeSegmentation;

const SHA256_DIGEST_BYTE_COUNT: usize = 32;

#[derive(Debug, Clone, PartialEq)]
pub struct PlatformTextRaster {
    pub text: String,
    pub width: usize,
    pub height: usize,
    pub rgba_pixels: Vec<[u8; RGBA_CHANNEL_COUNT]>,
    pub grapheme_bounds: Vec<PlatformTextGraphemeBounds>,
    pub report: PlatformTextRasterReport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformTextRasterCrop {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[u8; RGBA_CHANNEL_COUNT]>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlatformTextGraphemeBounds {
    pub byte_start: usize,
    pub byte_end: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlatformTextGraphemeRange {
    pub byte_start: usize,
    pub byte_end: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlatformTextHit {
    pub byte_start: usize,
    pub byte_end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformTextRasterReport {
    pub resolved_emoji_font_family: Option<String>,
    pub color_emoji_font_available: bool,
    pub emoji_face: PlatformColorEmojiFaceRecord,
    pub cache_hit: bool,
    pub stats: PlatformTextRasterStats,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PlatformTextRasterStats {
    pub cache_entries: usize,
    pub cache_hits: usize,
    pub cache_misses: usize,
    pub font_database_loads: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformTextRasterError {
    EmptyText,
    NonFiniteLayoutExtent,
    MetricsFrameScaleMismatch {
        expected_bits: u32,
        actual_bits: u32,
    },
    CatalogAccess,
    CatalogConfigurationMismatch,
    ColorEmojiUnavailable {
        face: Box<PlatformColorEmojiFaceRecord>,
    },
    RasterTooLarge {
        width: usize,
        height: usize,
        max_pixels: usize,
    },
}

#[path = "types/platform_text_raster.rs"]
mod platform_text_raster;
