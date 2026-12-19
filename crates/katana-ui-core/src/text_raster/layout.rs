use crate::render_model::UiTextSpan;

use crate::text_raster::catalog_types::PlatformColorEmojiFaceRecord;

use crate::text_raster::model::{
    PlatformTextGraphemeBounds, PlatformTextLineMetrics, PlatformTextMetrics,
    PlatformTextMetricsRequest, PlatformTextRasterError, PlatformTextRasterRequest,
    RGBA_CHANNEL_COUNT,
};

use cosmic_text::{
    Align, Attrs, BorrowedWithFontSystem, Buffer, FontSystem, Metrics, Shaping, SwashCache, Wrap,
};

mod attributes;

mod face_metrics;

mod metrics;

mod raster;

use attributes::{attrs_for_span, normalized_runs};

use face_metrics::collect_face_line_heights;

use metrics::collect_grapheme_advances;

use raster::{collect_grapheme_bounds, collect_pixels, raster_extent};

const FALLBACK_LAYOUT_WIDTH: f32 = 4096.0;

const FALLBACK_LAYOUT_HEIGHT: f32 = 4096.0;

const MAX_LAYOUT_WIDTH: f32 = 8192.0;

const MAX_RASTER_DIMENSION: usize = 8192;

const MAX_RASTER_PIXELS: usize = 16_777_216;

const MIN_FONT_SIZE_PX: f32 = 1.0;

const MIN_GRAPHEME_EXTENT_PX: f32 = 1.0;

const MIN_RASTER_DIMENSION: f32 = 1.0;

const MIN_GRAPHEME_COUNT: usize = 1;

const REGULAR_WEIGHT: u16 = 400;

const BOLD_WEIGHT: u16 = 700;

const OPAQUE_COLOR_CHANNEL: u8 = u8::MAX;

pub(crate) struct TextLayoutRasterizer;

#[path = "layout/resolved_faces.rs"]
mod resolved_faces;

pub(crate) use resolved_faces::{ResolvedTextFace, ResolvedTextFaces};

pub(crate) struct LayoutRaster {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) rgba_pixels: Vec<[u8; RGBA_CHANNEL_COUNT]>,
    pub(crate) grapheme_bounds: Vec<PlatformTextGraphemeBounds>,
}

type Measurement = (
    f32,
    f32,
    f32,
    Vec<(cosmic_text::fontdb::ID, f32)>,
    f32,
    Vec<crate::text_raster::model::PlatformTextGraphemeAdvance>,
);

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;

#[path = "layout/measure.rs"]
mod measure;

#[path = "layout/metrics_line_request.rs"]
mod metrics_line_request;
use metrics_line_request::validate_metrics_request;
