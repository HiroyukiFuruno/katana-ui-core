use super::paint::Paint;
use super::render::show_entries;
use super::types::{
    EguiSourceAddressStripError, EguiSourceAddressStripOutput, SourceAddressLabelRasterEvidence,
    SourceAddressPaintPlan, SourceAddressRenderStyle,
};
use crate::egui::text_surface::{
    EguiTextSurfaceAdapter, SharedTextMetrics, TextSurfaceArtifactFrame,
};
use crate::egui::texture_cache::RgbaTextureCache;
use crate::molecule::structured::source_address_strip::SourceAddressStrip;
use crate::text_raster::PlatformTextRasterizer;
use crate::text_surface::TextSurface;

pub struct EguiSourceAddressStripAdapter {
    pub(crate) field_id: egui::Id,
    pub(crate) text_surface_adapter: EguiTextSurfaceAdapter,
    pub(crate) text_rasterizer: PlatformTextRasterizer,
    pub(crate) metrics: SharedTextMetrics,
    pub(in crate::egui) textures: RgbaTextureCache,
    pub(crate) surface: Option<TextSurface>,
    pub(crate) last_input_artifact: Option<TextSurfaceArtifactFrame>,
    pub(crate) last_label_rasters: Vec<SourceAddressLabelRasterEvidence>,
    pub(crate) last_paint_plan: Option<SourceAddressPaintPlan>,
}

impl EguiSourceAddressStripAdapter {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        strip: &mut SourceAddressStrip,
    ) -> Result<EguiSourceAddressStripOutput, EguiSourceAddressStripError> {
        self.show_with_style(ui, strip, &SourceAddressRenderStyle::default())
    }
    pub fn show_with_style(
        &mut self,
        ui: &mut egui::Ui,
        strip: &mut SourceAddressStrip,
        style: &SourceAddressRenderStyle,
    ) -> Result<EguiSourceAddressStripOutput, EguiSourceAddressStripError> {
        let mut output = EguiSourceAddressStripOutput {
            event_classes: Vec::new(),
            submissions: Vec::new(),
        };
        self.last_label_rasters.clear();
        self.last_input_artifact = None;
        self.last_paint_plan = None;
        let mut surface = self.prepare_input(strip, style);
        let mut paint_plan = SourceAddressPaintPlan {
            surface_bounds: Paint::ui_rect(ui.available_rect_before_wrap()),
            operations: Vec::new(),
        };
        let field =
            self.show_input_row(ui, strip, &mut surface, style, &mut paint_plan, &mut output)?;
        if strip.history_open() {
            output.record_all(show_entries(self, &mut paint_plan, ui, strip, true, style)?);
        }
        if strip.candidates_open() {
            output.record_all(show_entries(
                self,
                &mut paint_plan,
                ui,
                strip,
                false,
                style,
            )?);
        }
        Paint::paint_button_plan(ui, self, Some(&paint_plan));
        self.last_paint_plan = Some(paint_plan);
        self.last_input_artifact = Some(field.artifact.clone());
        self.surface = Some(surface);
        Ok(output)
    }
}

#[cfg(test)]
#[path = "adapter_tests.rs"]
mod tests;
