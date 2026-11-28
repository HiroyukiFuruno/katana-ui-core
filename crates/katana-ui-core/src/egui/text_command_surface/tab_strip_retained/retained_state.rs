mod items;

use super::support::ui_rect;
use super::{
    Arc, DEFAULT_TEXTURE_CACHE_CAPACITY, EguiTextSurfaceAdapter, NAVIGATION_AREA_WIDTH_PX,
    PlatformFontCatalog, PlatformTextMetricsFrame, PlatformTextRasterConfig, Rc, RefCell,
    RgbaTextureCache, TAB_STRIP_HEIGHT_PX, TabStripOverlayState, TabStripPaintOperation,
    TabStripPaintOperationKind, TabStripPaintPlan, TabStripProjection, TabStripProjectionLease,
    TabStripRetainedError, TabStripRetainedState, TabStripRootOutput, TabStripRouteTable,
    TabStripTextRasterizer, UiSvgRasterConfig, UiSvgRasterizer,
};

impl TabStripRetainedState {
    pub(crate) fn from_lease(
        lease: TabStripProjectionLease,
        catalog: Arc<PlatformFontCatalog>,
        config: PlatformTextRasterConfig,
    ) -> Result<Self, TabStripRetainedError> {
        let (projection, port) = lease.into_parts();
        let routes = TabStripRouteTable::from_projection(&projection);
        let active_reveal_pending = projection.scroll_presentation.request_active_reveal;
        Ok(Self {
            projection,
            port,
            rasterizer: TabStripTextRasterizer::with_catalog(Arc::clone(&catalog), config.clone())
                .map_err(TabStripRetainedError::Raster)?,
            svg_rasterizer: UiSvgRasterizer::new(UiSvgRasterConfig::default()),
            textures: RgbaTextureCache::new(DEFAULT_TEXTURE_CACHE_CAPACITY),
            routes,
            active_reveal_pending,
            horizontal_scroll_offset: 0.0,
            next_nonce: 0,
            overlay: TabStripOverlayState::Closed,
            overlay_input: Default::default(),
            rename_adapter: EguiTextSurfaceAdapter::with_catalog_and_metrics(
                catalog,
                config,
                Rc::new(RefCell::new(PlatformTextMetricsFrame::new())),
            )
            .map_err(TabStripRetainedError::Raster)?,
            drag: None,
            group_drag: None,
            drag_release_pending: false,
            group_drag_release_pending: false,
            drag_candidates: Vec::new(),
            tab_viewport: None,
            group_drag_candidates: Vec::new(),
            inline_rename_consumed: Vec::new(),
            member_color: None,
            pending_rename_start: None,
            pending_rename_changes: None,
            pending_proposal_batch: None,
        })
    }

    pub(crate) fn show(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<TabStripRootOutput, TabStripRetainedError> {
        self.flush_rename_start()?;
        self.flush_rename_changes()?;
        self.flush_proposal_batch()?;
        self.routes.begin_frame();
        self.drag_candidates.clear();
        self.group_drag_candidates.clear();
        let revision = self.projection.revision;
        let correlation = self.projection.correlation.copy_for_route();
        let drop_policy = self.projection.drop_policy;
        let projection = std::mem::replace(
            &mut self.projection,
            TabStripProjection {
                revision,
                correlation: correlation.copy_for_route(),
                tabs: Vec::new(),
                groups: Vec::new(),
                root_items: Vec::new(),
                capabilities: Default::default(),
                navigation: None,
                scroll_presentation: Default::default(),
                drop_policy,
            },
        );
        let mut active_reveal_pending = self.active_reveal_pending;
        let result = self.show_projection(
            ui,
            &projection,
            &mut active_reveal_pending,
            self.horizontal_scroll_offset,
        );
        if result.is_ok() {
            self.active_reveal_pending = active_reveal_pending;
            self.horizontal_scroll_offset = result
                .as_ref()
                .map(|output| output.horizontal_scroll_offset)
                .unwrap_or(self.horizontal_scroll_offset);
        }
        self.projection = projection;
        result
    }

    pub(super) fn show_projection(
        &mut self,
        ui: &mut egui::Ui,
        projection: &TabStripProjection,
        active_reveal_pending: &mut bool,
        horizontal_scroll_offset: f32,
    ) -> Result<TabStripRootOutput, TabStripRetainedError> {
        self.overlay_input.opened_by_secondary = None;
        let (bounds, tab_bounds) = projection_bounds(ui, projection);
        let mut operations = vec![TabStripPaintOperation {
            clip_bounds: ui_rect(bounds),
            kind: TabStripPaintOperationKind::Fill {
                bounds: ui_rect(bounds),
                color_rgba: [36, 36, 36, 255],
            },
        }];
        let next_horizontal_scroll_offset = self.render_scrolled_items(
            ui,
            projection,
            tab_bounds,
            horizontal_scroll_offset,
            &mut operations,
            active_reveal_pending,
        )?;
        self.resolve_tab_drag(
            ui,
            tab_bounds,
            projection.capabilities.tab_drop_at_end_available,
            &mut operations,
        )?;
        self.resolve_group_drag(ui, tab_bounds, &mut operations)?;
        self.render_navigation(ui, projection, tab_bounds, bounds, &mut operations)?;
        ui.allocate_rect(bounds, egui::Sense::hover());
        let overlay_paint_plan = self.render_overlay(ui, projection)?;
        Ok(TabStripRootOutput {
            paint_plan: TabStripPaintPlan {
                surface_bounds: ui_rect(bounds),
                operations,
            },
            overlay_paint_plan,
            horizontal_scroll_offset: next_horizontal_scroll_offset,
        })
    }
}

fn projection_bounds(ui: &egui::Ui, projection: &TabStripProjection) -> (egui::Rect, egui::Rect) {
    let available = ui.available_rect_before_wrap();
    let bounds = egui::Rect::from_min_size(
        available.min,
        egui::vec2(
            available.width(),
            TAB_STRIP_HEIGHT_PX.min(available.height()),
        ),
    );
    let navigation_width = projection
        .navigation
        .as_ref()
        .map_or(0.0, |_| NAVIGATION_AREA_WIDTH_PX);
    let tab_bounds = egui::Rect::from_min_size(
        bounds.min,
        egui::vec2(
            (bounds.width() - navigation_width).max(1.0),
            bounds.height(),
        ),
    );
    (bounds, tab_bounds)
}

#[cfg(test)]
#[path = "retained_state_tests.rs"]
mod tests;
