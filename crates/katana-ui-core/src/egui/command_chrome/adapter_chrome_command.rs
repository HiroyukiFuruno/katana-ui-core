#[cfg(test)]
use super::Arc;
use super::{
    CommandChromePaintStyle, CommandChromeRasterStyle, CommandChromeToolbar,
    EguiCommandChromeAdapter, EguiCommandChromeError, EguiCommandChromeOutput,
    PlatformTextRasterConfig, PlatformTextRasterResources, PlatformTextRasterizer, Rc, RefCell,
    Size, UiRect, UiSvgRasterConfig, UiSvgRasterizer, paint_command_chrome, toolbar_size,
};

impl EguiCommandChromeAdapter {
    #[cfg(test)]
    pub(crate) fn catalog(&self) -> Arc<crate::text_raster::PlatformFontCatalog> {
        self.text_rasterizer.catalog()
    }

    #[cfg(test)]
    pub(crate) fn with_catalog_and_metrics(
        catalog: Arc<crate::text_raster::PlatformFontCatalog>,
        text: PlatformTextRasterConfig,
        svg: UiSvgRasterConfig,
        metrics: crate::egui::text_surface::SharedTextMetrics,
    ) -> Result<Self, EguiCommandChromeError> {
        Ok(Self {
            text_surface_adapter:
                crate::egui::text_surface::EguiTextSurfaceAdapter::with_catalog_and_metrics(
                    Arc::clone(&catalog),
                    text.clone(),
                    Rc::clone(&metrics),
                )?,
            text_rasterizer: PlatformTextRasterizer::with_catalog(catalog, text)?,
            svg_rasterizer: UiSvgRasterizer::new(svg),
            textures: crate::egui::texture_cache::RgbaTextureCache::new(
                crate::egui::texture_cache::DEFAULT_TEXTURE_CACHE_CAPACITY,
            ),
            search_surfaces: None,
            metrics,
            dropdown_primary_press: None,
            floating_pointer_exclusions: Vec::new(),
        })
    }

    pub(crate) fn with_resources_and_metrics(
        resources: &PlatformTextRasterResources,
        svg: UiSvgRasterConfig,
        metrics: crate::egui::text_surface::SharedTextMetrics,
    ) -> Self {
        Self {
            text_surface_adapter:
                crate::egui::text_surface::EguiTextSurfaceAdapter::with_resources_and_metrics(
                    resources,
                    Rc::clone(&metrics),
                ),
            text_rasterizer: resources.rasterizer(),
            svg_rasterizer: UiSvgRasterizer::new(svg),
            textures: crate::egui::texture_cache::RgbaTextureCache::new(
                crate::egui::texture_cache::DEFAULT_TEXTURE_CACHE_CAPACITY,
            ),
            search_surfaces: None,
            metrics,
            dropdown_primary_press: None,
            floating_pointer_exclusions: Vec::new(),
        }
    }

    pub(crate) fn measure_toolbar(
        &mut self,
        ui: &egui::Ui,
        toolbar: &CommandChromeToolbar,
        raster_style: &CommandChromeRasterStyle,
    ) -> Result<Size, EguiCommandChromeError> {
        let rendered = toolbar
            .actions()
            .iter()
            .map(|action| {
                self.render_action(ui, action, toolbar.display_mode_model(), raster_style)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let size = toolbar_size(ui, &rendered);
        Ok(Size::new(size.x.ceil() as u32, size.y.ceil() as u32))
    }

    #[must_use]
    pub fn new(text: PlatformTextRasterConfig, svg: UiSvgRasterConfig) -> Self {
        Self {
            text_surface_adapter: crate::egui::text_surface::EguiTextSurfaceAdapter::new(
                text.clone(),
            ),
            text_rasterizer: PlatformTextRasterizer::new(text),
            svg_rasterizer: UiSvgRasterizer::new(svg),
            textures: crate::egui::texture_cache::RgbaTextureCache::new(
                crate::egui::texture_cache::DEFAULT_TEXTURE_CACHE_CAPACITY,
            ),
            search_surfaces: None,
            metrics: Rc::new(RefCell::new(
                crate::text_raster::PlatformTextMetricsFrame::new(),
            )),
            dropdown_primary_press: None,
            floating_pointer_exclusions: Vec::new(),
        }
    }

    pub(crate) fn floating_pointer_exclusions(&self) -> &[UiRect] {
        &self.floating_pointer_exclusions
    }

    pub fn show_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        toolbar: &mut CommandChromeToolbar,
        raster_style: &CommandChromeRasterStyle,
        paint_style: &CommandChromePaintStyle,
    ) -> Result<EguiCommandChromeOutput, EguiCommandChromeError> {
        let output = self.show_toolbar_unpainted(
            ui,
            toolbar,
            raster_style,
            paint_style,
            crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::Toolbar,
        )?;
        paint_command_chrome(ui, &mut self.textures, &output.artifact.paint_plan);
        Ok(output)
    }
}

impl Default for EguiCommandChromeAdapter {
    fn default() -> Self {
        Self::new(
            PlatformTextRasterConfig::default(),
            UiSvgRasterConfig::default(),
        )
    }
}
