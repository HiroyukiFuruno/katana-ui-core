use super::{
    PlatformTextLineMetrics, PlatformTextRaster, PlatformTextRasterError, PlatformTextRasterReport,
    PlatformTextRasterRequest, PlatformTextRasterizer, TextLayoutRasterizer,
};

impl PlatformTextRasterizer {
    pub fn measure_line_metrics(
        &mut self,
        request: &PlatformTextRasterRequest,
    ) -> Result<PlatformTextLineMetrics, PlatformTextRasterError> {
        let emoji_face = self.catalog.emoji_face().clone();
        self.catalog
            .with_font_system_for_face_selection(self.face_selection, |font_system| {
                TextLayoutRasterizer::line_metrics(
                    font_system,
                    request,
                    &emoji_face,
                    &self.text_faces,
                )
            })
            .map_err(|_| PlatformTextRasterError::CatalogAccess)?
    }

    pub(super) fn cached_result(&self, cached: &PlatformTextRaster) -> PlatformTextRaster {
        let mut result = cached.clone();
        result.report = self.report(true);
        result
    }

    pub(super) fn insert_cache(&mut self, key: String, raster: PlatformTextRaster) {
        if self.cache.len() >= self.cache_capacity
            && let Some(oldest) = self.cache_order.pop_front()
        {
            self.cache.remove(&oldest);
        }
        self.cache_order.push_back(key.clone());
        self.cache.insert(key, raster);
        self.stats.cache_entries = self.cache.len();
    }

    pub(super) fn report(&self, cache_hit: bool) -> PlatformTextRasterReport {
        let emoji_face = self.catalog.emoji_face().clone();
        PlatformTextRasterReport {
            resolved_emoji_font_family: emoji_face.resolved_family().map(str::to_string),
            color_emoji_font_available: emoji_face.is_available(),
            emoji_face,
            cache_hit,
            stats: self.stats,
        }
    }
}

pub(super) fn cache_key(request: &PlatformTextRasterRequest) -> String {
    format!("{request:?}")
}
