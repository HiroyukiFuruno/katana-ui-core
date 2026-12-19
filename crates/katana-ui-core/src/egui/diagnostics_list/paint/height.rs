use super::{
    DiagnosticsListPaintOperationKind, DiagnosticsListPaintPlan, DiagnosticsListStyle,
    DiagnosticsPaint, EguiDiagnosticsListAdapter, EguiDiagnosticsListError, LogicalRasterExtent,
    diagnostics_text_request, rgba_texture_tiles,
};

impl EguiDiagnosticsListAdapter {
    pub(in super::super) fn text_width(
        &mut self,
        text: &str,
        style: &DiagnosticsListStyle,
        scale: f32,
    ) -> Result<f32, EguiDiagnosticsListError> {
        let raster = self
            .text_rasterizer
            .rasterize(&diagnostics_text_request(text, style, None, scale))?;
        Ok(LogicalRasterExtent::size(&raster, scale).0 as f32)
    }

    pub(in super::super) fn paint_plan(&mut self, ui: &egui::Ui, plan: &DiagnosticsListPaintPlan) {
        for operation in &plan.operations {
            let painter = ui
                .painter()
                .with_clip_rect(DiagnosticsPaint::egui_rect(operation.clip_bounds));
            match &operation.kind {
                DiagnosticsListPaintOperationKind::Fill { bounds, color_rgba } => {
                    painter.rect_filled(
                        DiagnosticsPaint::egui_rect(*bounds),
                        0.0,
                        DiagnosticsPaint::color(*color_rgba),
                    );
                }
                DiagnosticsListPaintOperationKind::Texture { bounds, texture } => {
                    let max_texture_side = ui.ctx().input(|input| input.max_texture_side).max(1);
                    for (tile_bounds, tile) in rgba_texture_tiles(
                        *bounds,
                        &texture.identity,
                        texture.width,
                        texture.height,
                        &texture.rgba_pixels,
                        max_texture_side,
                    ) {
                        let handle = self.textures.texture_for_rgba(
                            ui.ctx(),
                            &tile.identity,
                            tile.width as usize,
                            tile.height as usize,
                            &tile.rgba_pixels,
                        );
                        painter.image(
                            handle.id(),
                            DiagnosticsPaint::egui_rect(tile_bounds),
                            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                    }
                }
            }
        }
    }

    pub(in super::super) fn row_height(
        &self,
        item: &crate::molecule::DiagnosticItem,
        expanded_ids: &std::collections::BTreeSet<crate::molecule::DiagnosticId>,
        style: &DiagnosticsListStyle,
    ) -> f32 {
        style.row_height
            + if expanded_ids.contains(&item.id) {
                Self::item_preview_height(item, style)
            } else {
                0.0
            }
    }

    pub(in super::super) fn item_preview_height(
        item: &crate::molecule::DiagnosticItem,
        style: &DiagnosticsListStyle,
    ) -> f32 {
        let line_count = item
            .fix_preview
            .as_ref()
            .map_or(1, |preview| preview.diff.lines().len().max(1));
        style.preview_padding + line_count as f32 * style.preview_line_height
    }
}
