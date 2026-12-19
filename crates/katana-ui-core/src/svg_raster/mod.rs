mod paint;
mod types;

use paint::{RGBA_CHANNEL_COUNT, SvgPaintProcessor};
use resvg::usvg;
use std::collections::{HashMap, VecDeque};
use tiny_skia::{Pixmap, Transform};
pub use types::{
    UiSvgRaster, UiSvgRasterConfig, UiSvgRasterError, UiSvgRasterMetadata, UiSvgRasterRequest,
    UiSvgRasterStats, UiSvgRasterizer,
};

const DEFAULT_CACHE_CAPACITY: usize = 128;
const DEFAULT_MAX_DIMENSION_PX: u32 = 4_096;

impl Default for UiSvgRasterConfig {
    fn default() -> Self {
        Self {
            cache_capacity: DEFAULT_CACHE_CAPACITY,
            max_dimension_px: DEFAULT_MAX_DIMENSION_PX,
        }
    }
}

impl UiSvgRasterizer {
    #[must_use]
    pub fn new(config: UiSvgRasterConfig) -> Self {
        Self {
            config,
            cache: HashMap::new(),
            cache_order: VecDeque::new(),
            stats: UiSvgRasterStats::default(),
        }
    }

    #[must_use]
    pub const fn stats(&self) -> UiSvgRasterStats {
        self.stats
    }

    pub fn rasterize(
        &mut self,
        request: &UiSvgRasterRequest,
    ) -> Result<UiSvgRaster, UiSvgRasterError> {
        validate_request(&self.config, request)?;
        let cache_key = cache_key(request);
        if let Some(mut raster) = self.cache.get(&cache_key).cloned() {
            self.stats.cache_hits = self.stats.cache_hits.saturating_add(1);
            self.promote(&cache_key);
            raster.metadata.cache_hit = true;
            return Ok(raster);
        }

        self.stats.cache_misses = self.stats.cache_misses.saturating_add(1);
        let raster = render(request, cache_key.clone())?;
        self.insert(cache_key, raster.clone());
        Ok(raster)
    }

    fn insert(&mut self, cache_key: String, raster: UiSvgRaster) {
        self.remove_from_order(&cache_key);
        if self.cache.len() >= self.config.cache_capacity
            && let Some(oldest) = self.cache_order.pop_front()
        {
            self.cache.remove(&oldest);
            self.stats.evictions = self.stats.evictions.saturating_add(1);
        }
        self.cache_order.push_back(cache_key.clone());
        self.cache.insert(cache_key, raster);
    }

    fn promote(&mut self, cache_key: &str) {
        self.remove_from_order(cache_key);
        self.cache_order.push_back(cache_key.to_string());
    }

    fn remove_from_order(&mut self, cache_key: &str) {
        if let Some(index) = self.cache_order.iter().position(|entry| entry == cache_key) {
            self.cache_order.remove(index);
        }
    }
}

impl Default for UiSvgRasterizer {
    fn default() -> Self {
        Self::new(UiSvgRasterConfig::default())
    }
}

fn validate_request(
    config: &UiSvgRasterConfig,
    request: &UiSvgRasterRequest,
) -> Result<(), UiSvgRasterError> {
    if config.cache_capacity == 0 || config.max_dimension_px == 0 {
        return Err(UiSvgRasterError::InvalidConfiguration {
            cache_capacity: config.cache_capacity,
            max_dimension_px: config.max_dimension_px,
        });
    }
    if request.icon.svg_source.trim().is_empty() {
        return Err(UiSvgRasterError::EmptySource);
    }
    if request.width_px == 0 || request.height_px == 0 {
        return Err(UiSvgRasterError::InvalidDimensions {
            width_px: request.width_px,
            height_px: request.height_px,
        });
    }
    if request.width_px > config.max_dimension_px || request.height_px > config.max_dimension_px {
        return Err(UiSvgRasterError::DimensionsExceedMaximum {
            width_px: request.width_px,
            height_px: request.height_px,
            maximum: config.max_dimension_px,
        });
    }
    let _ = usize::try_from(request.width_px)
        .ok()
        .and_then(|width| {
            usize::try_from(request.height_px)
                .ok()
                .and_then(|height| width.checked_mul(height))
        })
        .and_then(|pixels| pixels.checked_mul(RGBA_CHANNEL_COUNT))
        .ok_or(UiSvgRasterError::PixelBufferOverflow {
            width_px: request.width_px,
            height_px: request.height_px,
        })?;
    Ok(())
}

fn render(
    request: &UiSvgRasterRequest,
    cache_key: String,
) -> Result<UiSvgRaster, UiSvgRasterError> {
    let source = SvgPaintProcessor::apply_paint_policy(&request.icon, request.color);
    let tree = usvg::Tree::from_str(
        &source,
        &usvg::Options::default(),
        &usvg::Resolvers::default(),
    )
    .map_err(|error| UiSvgRasterError::InvalidSvg(error.to_string()))?;
    let mut pixmap = Pixmap::new(request.width_px, request.height_px).ok_or(
        UiSvgRasterError::AllocationFailed {
            width_px: request.width_px,
            height_px: request.height_px,
        },
    )?;
    let size = tree.size();
    let scale_x = request.width_px as f32 / size.width().max(1.0);
    let scale_y = request.height_px as f32 / size.height().max(1.0);
    resvg::render(
        &tree,
        Transform::from_scale(scale_x, scale_y),
        &mut pixmap.as_mut(),
    );
    Ok(UiSvgRaster {
        width_px: request.width_px,
        height_px: request.height_px,
        rgba_unmultiplied: SvgPaintProcessor::apply_alpha(
            SvgPaintProcessor::unpremultiply(pixmap.data()),
            request.color.alpha,
        ),
        metadata: UiSvgRasterMetadata {
            cache_key,
            cache_hit: false,
            paint_policy: request.icon.paint_policy,
        },
    })
}

fn cache_key(request: &UiSvgRasterRequest) -> String {
    format!(
        "{}|{}|{:?}|{}x{}|{:02X}{:02X}{:02X}{:02X}",
        request.icon.svg_source,
        request.icon.view_box,
        request.icon.paint_policy,
        request.width_px,
        request.height_px,
        request.color.red,
        request.color.green,
        request.color.blue,
        request.color.alpha,
    )
}

#[cfg(test)]
#[path = "svg_raster_model/tests.rs"]
mod tests;
