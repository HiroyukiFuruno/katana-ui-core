//! Retained input initialization and draft updates before command controls.
use super::adapter::EguiSourceAddressStripAdapter;
use super::raster::Raster;
use super::types::{
    EguiSourceAddressStripError, EguiSourceAddressStripOutput, SourceAddressPaintOperation,
    SourceAddressPaintOperationKind, SourceAddressPaintPlan, SourceAddressRenderStyle,
};
use crate::atom::TextArea;
use crate::egui::text_surface::{EguiTextSurfaceInputPolicy, EguiTextSurfaceOutput};
use crate::molecule::structured::source_address_strip::SourceAddressStrip;
use crate::render_model::UiTextSpan;
use crate::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};
impl EguiSourceAddressStripAdapter {
    pub(super) fn prepare_input(
        &mut self,
        strip: &SourceAddressStrip,
        style: &SourceAddressRenderStyle,
    ) -> TextSurface {
        let enabled = strip.enabled();
        let visible = strip.presentation().visible().to_owned();
        let accessibility_label = strip.presentation().accessibility().to_owned();
        let field_id = self.field_id;
        let mut surface = self.surface.take().unwrap_or_else(|| {
            TextSurface::new(
                TextSurfaceProps::new(
                    TextArea::new(accessibility_label.clone())
                        .stable_state_id(format!("source-address:{field_id:?}"))
                        .value(strip.draft())
                        .placeholder(visible.clone())
                        .disabled(!enabled)
                        .min_rows(1)
                        .max_rows(1)
                        .ime_enabled(true),
                    Vec::<UiTextSpan>::new(),
                    TextSurfaceViewport::new(0, 0, style.input_width_px, style.input_height_px),
                )
                .accessibility_label(accessibility_label.clone()),
            )
        });
        let mut presentation = TextSurfacePresentation::from_props(surface.props());
        presentation.disabled = !enabled;
        let _ = surface.synchronize_presentation(presentation);
        surface.synchronize_value(strip.draft());
        surface
    }

    pub(super) fn show_input_row(
        &mut self,
        ui: &mut egui::Ui,
        strip: &mut SourceAddressStrip,
        surface: &mut TextSurface,
        style: &SourceAddressRenderStyle,
        paint_plan: &mut SourceAddressPaintPlan,
        output: &mut EguiSourceAddressStripOutput,
    ) -> Result<EguiTextSurfaceOutput, EguiSourceAddressStripError> {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            let rendered = self.text_surface_adapter.show_with_input_policy(
                ui,
                surface,
                &style.input_raster,
                &style.input_paint,
                &EguiTextSurfaceInputPolicy::default(),
            )?;
            append_input_plan(paint_plan, &rendered);
            /* WHY: 同じ入力frameで編集と送信が競合しても、送信条件は編集後のdraftに対して判定する。 */
            self.apply_text_surface_events(output, strip, &rendered.events);
            self.show_controls(ui, strip, style, paint_plan, output)?;
            Ok(rendered)
        }).inner
    }
}

fn append_input_plan(paint_plan: &mut SourceAddressPaintPlan, rendered: &EguiTextSurfaceOutput) {
    paint_plan
        .operations
        .extend(
            rendered
                .artifact
                .paint_plan
                .operations
                .iter()
                .cloned()
                .map(|operation| SourceAddressPaintOperation {
                    clip_bounds: operation.clip_bounds,
                    kind: SourceAddressPaintOperationKind::Input(Raster::sanitize_input_kind(
                        operation.kind,
                    )),
                }),
        );
}
