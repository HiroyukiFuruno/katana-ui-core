use crate::text_raster::catalog::PlatformFontCatalog;

#[cfg(feature = "raster-host")]
use crate::text_raster::catalog_types::PlatformFontCatalogFingerprint;

use crate::text_raster::config::{PlatformTextFaceSelection, PlatformTextRasterConfig};

use crate::text_raster::layout::{ResolvedTextFaces, TextLayoutRasterizer};

use crate::text_raster::model::{
    PlatformTextLineMetrics, PlatformTextMetrics, PlatformTextMetricsRequest, PlatformTextRaster,
    PlatformTextRasterError, PlatformTextRasterReport, PlatformTextRasterRequest,
    PlatformTextRasterStats,
};

use cosmic_text::SwashCache;

use std::collections::{HashMap, VecDeque};

use std::sync::Arc;

const MIN_CACHE_CAPACITY: usize = 1;

const INITIAL_FONT_DATABASE_LOADS: usize = 1;

pub struct PlatformTextRasterizer {
    catalog: Arc<PlatformFontCatalog>,
    swash_cache: SwashCache,
    cache: HashMap<String, PlatformTextRaster>,
    cache_order: VecDeque<String>,
    cache_capacity: usize,
    face_selection: PlatformTextFaceSelection,
    text_faces: ResolvedTextFaces,
    stats: PlatformTextRasterStats,
}

#[cfg(test)]
#[path = "rasterizer_tests.rs"]
mod tests;

#[path = "rasterizer/cache.rs"]
mod cache;
use cache::cache_key;

#[path = "rasterizer/catalog_face_selection.rs"]
mod catalog_face_selection;
