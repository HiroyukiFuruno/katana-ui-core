use super::{
    Arc, ContextMenu, ContextMenuAction, ContextMenuAdapterError, ContextMenuCloseReason,
    ContextMenuPaintStyle, ContextMenuPresentation, ContextMenuRasterStyle,
    ContextMenuTypeAheadBuffer, DEFAULT_TEXTURE_CACHE_CAPACITY, EguiContextMenuAdapter,
    EguiContextMenuOutput, MenuAreaOutput, PlatformTextRasterConfig, PlatformTextRasterResources,
    PlatformTextRasterizer, Rc, RefCell, RgbaTextureCache, SharedTextMetrics,
    TYPE_AHEAD_TIMEOUT_MS, TextSurfaceContextTargetAnchor, UiSvgRasterConfig, UiSvgRasterizer,
    core_items, is_outside_click, measure_and_build_plan, menu_bounds, visible_items,
};

impl EguiContextMenuAdapter {
    #[cfg(test)]
    pub(crate) fn catalog(&self) -> Arc<crate::text_raster::PlatformFontCatalog> {
        self.text_rasterizer.catalog()
    }

    #[cfg(test)]
    pub(crate) fn last_successful_bounds(&self) -> Option<crate::render_model::UiRect> {
        self.last_successful_bounds
    }

    pub(crate) fn with_catalog(
        catalog: Arc<crate::text_raster::PlatformFontCatalog>,
        config: PlatformTextRasterConfig,
    ) -> Result<Self, ContextMenuAdapterError> {
        Self::with_catalog_and_metrics(
            catalog,
            config,
            Rc::new(RefCell::new(
                crate::text_raster::PlatformTextMetricsFrame::new(),
            )),
        )
    }

    pub(crate) fn with_catalog_and_metrics(
        catalog: Arc<crate::text_raster::PlatformFontCatalog>,
        config: PlatformTextRasterConfig,
        metrics: SharedTextMetrics,
    ) -> Result<Self, ContextMenuAdapterError> {
        Ok(Self {
            menu: ContextMenu::new("kuc-context-menu"),
            presentation: ContextMenuPresentation::default(),
            anchor: None,
            submenu_path: Vec::new(),
            scroll_path: Vec::new(),
            vertical_scroll_offset: 0.0,
            focus_return: None,
            type_ahead: ContextMenuTypeAheadBuffer::new(TYPE_AHEAD_TIMEOUT_MS),
            text_rasterizer: PlatformTextRasterizer::with_catalog(catalog, config)?,
            metrics,
            svg_rasterizer: UiSvgRasterizer::new(UiSvgRasterConfig::default()),
            textures: RgbaTextureCache::new(DEFAULT_TEXTURE_CACHE_CAPACITY),
            last_successful_bounds: None,
        })
    }

    pub(crate) fn with_resources_and_metrics(
        resources: &PlatformTextRasterResources,
        metrics: SharedTextMetrics,
    ) -> Self {
        Self {
            menu: ContextMenu::new("kuc-context-menu"),
            presentation: ContextMenuPresentation::default(),
            anchor: None,
            submenu_path: Vec::new(),
            scroll_path: Vec::new(),
            vertical_scroll_offset: 0.0,
            focus_return: None,
            type_ahead: ContextMenuTypeAheadBuffer::new(TYPE_AHEAD_TIMEOUT_MS),
            text_rasterizer: resources.rasterizer(),
            metrics,
            svg_rasterizer: UiSvgRasterizer::new(UiSvgRasterConfig::default()),
            textures: RgbaTextureCache::new(DEFAULT_TEXTURE_CACHE_CAPACITY),
            last_successful_bounds: None,
        }
    }

    pub fn new(config: PlatformTextRasterConfig) -> Result<Self, ContextMenuAdapterError> {
        let catalog = Arc::new(crate::text_raster::PlatformFontCatalog::new(
            config.catalog_policy(),
        ));
        Self::with_catalog(catalog, config)
    }

    /// Synchronizes only opaque controlled presentation, preserving interaction state.
    pub fn synchronize_presentation(&mut self, presentation: ContextMenuPresentation) {
        if self.presentation != presentation {
            self.reset_scroll();
        }
        self.menu.synchronize_items(core_items(&presentation.items));
        self.presentation = presentation;
    }

    /// Returns whether this retained adapter currently owns an open menu surface.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.menu.is_open()
    }

    /// Receives an adapter-owned TextSurface fact; pixel coordinates are not public input.
    pub fn request_open(&mut self, anchor: TextSurfaceContextTargetAnchor) {
        self.anchor = Some(anchor);
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        raster_style: &ContextMenuRasterStyle,
        paint_style: &ContextMenuPaintStyle,
    ) -> Result<EguiContextMenuOutput, ContextMenuAdapterError> {
        if !self.presentation.visible {
            return Ok(self.close(ui, ContextMenuCloseReason::FocusReturn));
        }
        let Some(anchor) = self.anchor.clone() else {
            return Ok(EguiContextMenuOutput {
                record: None,
                events: Vec::new(),
                artifact: None,
            });
        };
        self.reset_scroll_for_current_path();
        let items = visible_items(&self.presentation.items, &self.submenu_path).to_vec();
        let measured = measure_and_build_plan(
            &mut self.text_rasterizer,
            &mut self.svg_rasterizer,
            &self.metrics,
            &items,
            raster_style,
            paint_style,
            ui.ctx().pixels_per_point(),
        )?;
        /* WHY: ContextMenuPlacementResolver remains the KUC-owned placement
         * contract; surface::menu_bounds delegates geometry resolution to it. */
        let bounds = menu_bounds(&anchor, measured.width, measured.height);
        self.apply_wheel_scroll(ui, bounds, measured.height);
        let opening = !self.menu.is_open();
        let mut events = self.open_if_needed(ui, &anchor, measured.width, measured.height);
        events.extend(self.apply_keyboard_actions(ui, &items, bounds, measured.height));
        let (
            area_response,
            MenuAreaOutput {
                actions: pointer_actions,
                item_frames,
            },
        ) = self.show_menu_area(ui, bounds, &items);
        area_response.request_focus();
        let focused = area_response.has_focus();
        events.extend(self.apply_actions(pointer_actions));
        /* WHY: The opener belongs to the target surface, not to the already-open menu.
         * A menu placed below the pointer would otherwise close on the same frame it is opened. */
        if !opening && ui.input(|input| is_outside_click(input, bounds)) {
            events.extend(self.apply_actions([ContextMenuAction::Close {
                reason: ContextMenuCloseReason::OutsideClick,
            }]));
        }
        if !self.menu.is_open() {
            return Ok(self.finish_closed(ui, events));
        }
        self.finish_open(ui, measured, bounds, anchor, item_frames, focused, events)
    }
}
