use super::paint::StatusBarPaint;
use super::types::{
    EguiStatusBarError, EguiStatusBarOutput, StatusBarLabelRasterEvidence, StatusBarPaintOperation,
    StatusBarPaintOperationKind, StatusBarPaintPlan, StatusBarRenderStyle,
};
use crate::egui::texture_cache::{DEFAULT_TEXTURE_CACHE_CAPACITY, RgbaTextureCache};
use crate::molecule::{StatusBar, StatusBarDensity, StatusBarMode};
use crate::text_raster::{
    PlatformTextRasterConfig, PlatformTextRasterResources, PlatformTextRasterizer,
};
use std::collections::BTreeMap;

const COMPACT_HEIGHT_REDUCTION_PX: u32 = 4;

pub struct EguiStatusBarAdapter {
    pub(super) id: egui::Id,
    pub(super) text_rasterizer: PlatformTextRasterizer,
    pub(super) textures: RgbaTextureCache,
    pub(super) last_paint_plan: Option<StatusBarPaintPlan>,
    pub(super) last_label_rasters: Vec<StatusBarLabelRasterEvidence>,
    pub(super) last_tooltip_segment: Option<String>,
    pub(super) segment_bounds: BTreeMap<String, egui::Rect>,
}

impl EguiStatusBarAdapter {
    pub fn new(
        id_source: impl std::hash::Hash + std::fmt::Debug,
    ) -> Result<Self, EguiStatusBarError> {
        let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
        Ok(Self::with_resources(id_source, &resources))
    }

    pub(crate) fn with_resources(
        id_source: impl std::hash::Hash + std::fmt::Debug,
        resources: &PlatformTextRasterResources,
    ) -> Self {
        Self {
            id: egui::Id::unique(id_source),
            text_rasterizer: resources.rasterizer(),
            textures: RgbaTextureCache::new(DEFAULT_TEXTURE_CACHE_CAPACITY),
            last_paint_plan: None,
            last_label_rasters: Vec::new(),
            last_tooltip_segment: None,
            segment_bounds: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn artifact_paint_plan(&self) -> Option<&StatusBarPaintPlan> {
        self.last_paint_plan.as_ref()
    }

    #[must_use]
    pub fn raster_evidence(&self) -> &[StatusBarLabelRasterEvidence] {
        &self.last_label_rasters
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        status: &mut StatusBar,
    ) -> Result<EguiStatusBarOutput, EguiStatusBarError> {
        let style = StatusBarRenderStyle::standard();
        self.show_with_style(ui, status, &style)
    }

    pub fn show_with_style(
        &mut self,
        ui: &mut egui::Ui,
        status: &mut StatusBar,
        style: &StatusBarRenderStyle,
    ) -> Result<EguiStatusBarOutput, EguiStatusBarError> {
        self.reset_frame_evidence();
        let width = ui.available_width().max(1.0);
        let height = self.height_for(status, style);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
        let (mut paint_plan, mut out) = self.initial_frame_output(rect, style);
        let render_result = self.render_frame(ui, rect, status, style, &mut paint_plan, &mut out);
        if let Err(error) = render_result {
            self.reset_frame_evidence();
            return Err(error);
        }
        self.paint_plan(ui, &paint_plan);
        self.last_paint_plan = Some(paint_plan.clone());
        out.paint_plan = paint_plan;
        Ok(out)
    }

    fn reset_frame_evidence(&mut self) {
        self.last_label_rasters.clear();
        self.segment_bounds.clear();
        self.last_paint_plan = None;
    }

    fn height_for(&self, status: &StatusBar, style: &StatusBarRenderStyle) -> f32 {
        (match status.density_value() {
            StatusBarDensity::Compact => {
                style.height_px.saturating_sub(COMPACT_HEIGHT_REDUCTION_PX)
            }
            StatusBarDensity::Default => style.height_px,
        }) as f32
    }

    fn initial_frame_output(
        &self,
        rect: egui::Rect,
        style: &StatusBarRenderStyle,
    ) -> (StatusBarPaintPlan, EguiStatusBarOutput) {
        let bounds = StatusBarPaint::ui_rect(rect);
        let paint_plan = StatusBarPaintPlan {
            surface_bounds: bounds,
            operations: vec![StatusBarPaintOperation {
                clip_bounds: bounds,
                kind: StatusBarPaintOperationKind::Fill {
                    bounds,
                    color_rgba: style.background_rgba,
                },
            }],
        };
        let out = EguiStatusBarOutput {
            events: Vec::new(),
            paint_plan: StatusBarPaintPlan {
                surface_bounds: bounds,
                operations: Vec::new(),
            },
        };
        (paint_plan, out)
    }

    fn render_frame(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        status: &mut StatusBar,
        style: &StatusBarRenderStyle,
        paint_plan: &mut StatusBarPaintPlan,
        out: &mut EguiStatusBarOutput,
    ) -> Result<(), EguiStatusBarError> {
        self.render_segments(ui, rect, status, style, paint_plan, out)?;
        if ui.input(|input| input.key_pressed(egui::Key::Escape))
            && let Some(id) = status.state().open_popover().cloned()
        {
            self.close_popover(ui, status, &id, out);
        }
        self.paint_open_popover(ui, status, paint_plan)
    }

    fn render_segments(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        status: &mut StatusBar,
        style: &StatusBarRenderStyle,
        paint_plan: &mut StatusBarPaintPlan,
        out: &mut EguiStatusBarOutput,
    ) -> Result<(), EguiStatusBarError> {
        if status.mode_value() == StatusBarMode::SingleMessage {
            if let Some(message) = status.single_message().map(str::to_owned) {
                let snapshot = super::render::SegmentSnapshot::single_message(
                    message,
                    status.label(),
                    status.severity_value(),
                );
                return self.paint_segment(ui, rect, &snapshot, style, paint_plan, out, status);
            }
            return Ok(());
        }
        for alignment in super::render::STATUS_ALIGNMENTS {
            self.paint_alignment(ui, rect, status, alignment, style, paint_plan, out)?;
        }
        Ok(())
    }
}
