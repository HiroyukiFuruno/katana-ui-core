#[cfg(feature = "raster-host")]
use super::PlatformFontCatalogFingerprint;
use super::{
    Arc, HashMap, INITIAL_FONT_DATABASE_LOADS, MIN_CACHE_CAPACITY, PlatformFontCatalog,
    PlatformTextFaceSelection, PlatformTextMetrics, PlatformTextMetricsRequest, PlatformTextRaster,
    PlatformTextRasterConfig, PlatformTextRasterError, PlatformTextRasterRequest,
    PlatformTextRasterStats, PlatformTextRasterizer, ResolvedTextFaces, SwashCache,
    TextLayoutRasterizer, VecDeque, cache_key,
};

impl PlatformTextRasterizer {
    #[must_use]
    pub fn new(config: PlatformTextRasterConfig) -> Self {
        Self::new_with_face_selection(config, PlatformTextFaceSelection::System)
    }

    #[must_use]
    pub fn new_with_face_selection(
        config: PlatformTextRasterConfig,
        face_selection: PlatformTextFaceSelection,
    ) -> Self {
        let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
        Self::from_matching_catalog_with_face_selection(catalog, config, face_selection)
    }

    pub fn with_catalog(
        catalog: Arc<PlatformFontCatalog>,
        config: PlatformTextRasterConfig,
    ) -> Result<Self, PlatformTextRasterError> {
        Self::with_catalog_and_face_selection(catalog, config, PlatformTextFaceSelection::System)
    }

    pub fn with_catalog_and_face_selection(
        catalog: Arc<PlatformFontCatalog>,
        config: PlatformTextRasterConfig,
        face_selection: PlatformTextFaceSelection,
    ) -> Result<Self, PlatformTextRasterError> {
        if catalog.policy() != &config.catalog_policy() {
            return Err(PlatformTextRasterError::CatalogConfigurationMismatch);
        }
        Ok(Self::from_matching_catalog_with_face_selection(
            catalog,
            config,
            face_selection,
        ))
    }

    #[must_use]
    pub fn catalog(&self) -> Arc<PlatformFontCatalog> {
        Arc::clone(&self.catalog)
    }

    #[cfg(feature = "raster-host")]
    pub(crate) fn layout_identity(
        &self,
    ) -> (PlatformFontCatalogFingerprint, PlatformTextFaceSelection) {
        (self.catalog.fingerprint(), self.face_selection)
    }

    pub(crate) fn from_matching_catalog_with_face_selection(
        catalog: Arc<PlatformFontCatalog>,
        config: PlatformTextRasterConfig,
        face_selection: PlatformTextFaceSelection,
    ) -> Self {
        let regular_font_faces = catalog.regular_font_faces();
        let text_faces = match face_selection {
            PlatformTextFaceSelection::System => ResolvedTextFaces::default(),
            PlatformTextFaceSelection::FirstCandidate => {
                ResolvedTextFaces::from_candidate_faces(regular_font_faces)
            }
            PlatformTextFaceSelection::CandidateChain => {
                ResolvedTextFaces::from_candidate_faces(regular_font_faces)
            }
        };
        Self {
            catalog,
            swash_cache: SwashCache::new(),
            cache: HashMap::new(),
            cache_order: VecDeque::new(),
            cache_capacity: config.cache_capacity.max(MIN_CACHE_CAPACITY),
            face_selection,
            text_faces,
            stats: PlatformTextRasterStats {
                font_database_loads: INITIAL_FONT_DATABASE_LOADS,
                ..PlatformTextRasterStats::default()
            },
        }
    }

    pub(super) fn request_contains_emoji(request: &PlatformTextRasterRequest) -> bool {
        request.spans.iter().any(|span| span.style.emoji)
    }

    #[must_use]
    pub const fn stats(&self) -> PlatformTextRasterStats {
        self.stats
    }

    pub fn rasterize(
        &mut self,
        request: &PlatformTextRasterRequest,
    ) -> Result<PlatformTextRaster, PlatformTextRasterError> {
        if request.spans.iter().all(|span| span.text.is_empty()) {
            return Err(PlatformTextRasterError::EmptyText);
        }
        if !request.scale_factor.is_finite() {
            return Err(PlatformTextRasterError::NonFiniteLayoutExtent);
        }
        if Self::request_contains_emoji(request) && !self.catalog.emoji_face().is_available() {
            return Err(PlatformTextRasterError::ColorEmojiUnavailable {
                face: Box::new(self.catalog.emoji_face().clone()),
            });
        }
        let key = cache_key(request);
        if let Some(cached) = self.cache.get(&key) {
            self.stats.cache_hits += 1;
            return Ok(self.cached_result(cached));
        }
        self.stats.cache_misses += 1;
        let mut raster = self.rasterize_uncached(request)?;
        self.insert_cache(key, raster.clone());
        raster.report = self.report(false);
        Ok(raster)
    }

    pub fn measure_text(
        &mut self,
        request: &PlatformTextMetricsRequest,
    ) -> Result<PlatformTextMetrics, PlatformTextRasterError> {
        if request.text.is_empty() {
            return Err(PlatformTextRasterError::EmptyText);
        }
        let emoji_face = self.catalog.emoji_face().clone();
        self.catalog
            .with_font_system_for_face_selection(self.face_selection, |font_system| {
                TextLayoutRasterizer::measure(font_system, request, &emoji_face, &self.text_faces)
            })
            .map_err(|_| PlatformTextRasterError::CatalogAccess)?
    }

    pub(super) fn rasterize_uncached(
        &mut self,
        request: &PlatformTextRasterRequest,
    ) -> Result<PlatformTextRaster, PlatformTextRasterError> {
        let emoji_face = self.catalog.emoji_face().clone();
        let raster = self
            .catalog
            .with_font_system_for_face_selection(self.face_selection, |font_system| {
                TextLayoutRasterizer::rasterize(
                    font_system,
                    &mut self.swash_cache,
                    request,
                    &emoji_face,
                    &self.text_faces,
                )
            })
            .map_err(|_| PlatformTextRasterError::CatalogAccess)??;
        Ok(PlatformTextRaster {
            text: request.text(),
            width: raster.width,
            height: raster.height,
            rgba_pixels: raster.rgba_pixels,
            grapheme_bounds: raster.grapheme_bounds,
            report: self.report(false),
        })
    }
}
