use super::accessibility::publish_menu;
use super::artifact::artifact_frame;
use super::interaction::{is_outside_click, keyboard_actions};
use super::paint::{measure_and_build_plan, paint_plan, translate_plan};
use super::presentation::{core_items, visible_items};
use super::surface::{MenuAreaOutput, egui_rect, menu_bounds, menu_items};
use super::types::{
    ContextMenuAdapterError, ContextMenuPaintStyle, ContextMenuPresentation,
    ContextMenuRasterStyle, EguiContextMenuAdapter, EguiContextMenuFrameRecord,
    EguiContextMenuOutput,
};
use crate::egui::text_surface::SharedTextMetrics;
use crate::egui::text_surface::TextSurfaceContextTargetAnchor;
use crate::egui::texture_cache::{DEFAULT_TEXTURE_CACHE_CAPACITY, RgbaTextureCache};
use crate::molecule::selection::{
    ContextMenu, ContextMenuAction, ContextMenuCloseReason, ContextMenuEvent,
    ContextMenuTypeAheadBuffer,
};
use crate::svg_raster::{UiSvgRasterConfig, UiSvgRasterizer};
use crate::text_raster::{
    PlatformTextRasterConfig, PlatformTextRasterResources, PlatformTextRasterizer,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

const TYPE_AHEAD_TIMEOUT_MS: u64 = 1_000;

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

    fn apply_keyboard_actions(
        &mut self,
        ui: &egui::Ui,
        items: &[super::types::ContextMenuPresentationItem],
        bounds: crate::render_model::UiRect,
        height: u32,
    ) -> Vec<ContextMenuEvent> {
        let keyboard = ui.input(|input| {
            keyboard_actions(
                input,
                items,
                &mut self.submenu_path,
                self.menu.current_highlighted_path(),
                &mut self.type_ahead,
            )
        });
        let changed = keyboard
            .iter()
            .any(|action| matches!(action, ContextMenuAction::Highlight { .. }));
        let events = self.apply_actions(keyboard);
        if changed {
            self.reveal_keyboard_highlight(bounds, height, items.len());
        }
        events
    }

    fn show_menu_area(
        &self,
        ui: &mut egui::Ui,
        bounds: crate::render_model::UiRect,
        items: &[super::types::ContextMenuPresentationItem],
    ) -> (egui::Response, MenuAreaOutput) {
        let area_id = ui.scope_id().with("kuc-context-menu-surface");
        let parent_enabled = ui.is_enabled();
        crate::egui::measured_area::initialize(ui.ctx(), area_id, egui_rect(bounds));
        let area = egui::Area::new(area_id)
            .order(egui::Order::Foreground)
            .constrain(false)
            .fixed_pos(egui::pos2(bounds.x as f32, bounds.y as f32))
            .enabled(parent_enabled)
            .show(ui.ctx(), |menu_ui| {
                menu_ui.set_min_size(egui::vec2(bounds.width as f32, bounds.height as f32));
                menu_ui.set_clip_rect(egui_rect(bounds));
                publish_menu(menu_ui, area_id, bounds);
                egui::ScrollArea::vertical()
                    .id_salt(area_id.with(("overflow-clip", &self.submenu_path)))
                    .scroll_source(egui::scroll_area::ScrollSource::NONE)
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .auto_shrink([false, false])
                    .max_width(bounds.width as f32)
                    .max_height(bounds.height as f32)
                    .content_margin(egui::Margin::ZERO)
                    .vertical_scroll_offset(0.0)
                    .show(menu_ui, |scroll_ui| {
                        scroll_ui.set_clip_rect(egui_rect(bounds));
                        menu_items(
                            scroll_ui,
                            area_id,
                            bounds,
                            items,
                            &self.submenu_path,
                            self.vertical_scroll_offset,
                        )
                    })
                    .inner
            });
        (area.response, area.inner)
    }

    fn finish_open(
        &mut self,
        ui: &mut egui::Ui,
        measured: super::paint::ContextMenuMeasuredPlan,
        bounds: crate::render_model::UiRect,
        anchor: TextSurfaceContextTargetAnchor,
        item_frames: Vec<super::types::EguiContextMenuItemFrame>,
        focused: bool,
        events: Vec<ContextMenuEvent>,
    ) -> Result<EguiContextMenuOutput, ContextMenuAdapterError> {
        let plan = translate_plan(&measured, bounds, self.vertical_scroll_offset);
        paint_plan(ui, &mut self.textures, &plan);
        self.last_successful_bounds = Some(bounds);
        let record = EguiContextMenuFrameRecord {
            bounds,
            viewport_bounds: anchor.viewport_bounds(),
            highlighted_path: self.menu.current_highlighted_path().to_vec(),
            focused,
            items: item_frames,
        };
        let artifact = artifact_frame(record.clone(), plan, events.clone())?;
        Ok(EguiContextMenuOutput {
            record: Some(record),
            events,
            artifact: Some(artifact),
        })
    }
}
