use super::{
    AccessKitTargetClass, DialogPainter, DialogText, Digest, EguiTextSurfaceDrawLayer,
    HORIZONTAL_PADDING, PlatformTextRasterRequest, Sha256, TextCommandSurfaceStyle,
    TextSurfacePaintOperation, TextSurfacePaintOperationKind, TextSurfacePaintTexture,
    VERTICAL_PADDING, publish_labeled_button_accesskit, rect, styled_spans, texture_tiles,
};

impl DialogPainter {
    pub(super) fn rasterize_label(
        &mut self,
        text: DialogText<'_>,
        style: &TextCommandSurfaceStyle,
        width: f32,
        scale: f32,
    ) -> Result<crate::text_raster::PlatformTextRaster, String> {
        let spans = styled_spans(text, style);
        self.rasterizer
            .rasterize(&PlatformTextRasterRequest {
                spans,
                font: style.text_raster.font.clone(),
                fallback_color_rgba: style.text_raster.fallback_color_rgba,
                line_height_px: style.text_raster.line_height_px,
                max_width_px: Some((width - HORIZONTAL_PADDING * 2.0).max(1.0)),
                scale_factor: scale,
            })
            .map_err(|error| error.to_string())
    }

    pub(super) fn paint_label_texture(
        &mut self,
        ui: &egui::Ui,
        bounds: egui::Rect,
        scale: f32,
        raster: crate::text_raster::PlatformTextRaster,
        operations: &mut Vec<TextSurfacePaintOperation>,
    ) {
        let pixels: Vec<u8> = raster.rgba_pixels.iter().flatten().copied().collect();
        let texture = TextSurfacePaintTexture {
            identity: format!("kuc.dialog:{}", hex::encode(Sha256::digest(&pixels))),
            width: raster.width as u32,
            height: raster.height as u32,
            rgba_pixels: pixels,
        };
        let text_bounds = egui::Rect::from_min_size(
            bounds.min + egui::vec2(HORIZONTAL_PADDING, VERTICAL_PADDING),
            egui::vec2(texture.width as f32 / scale, texture.height as f32 / scale),
        );
        self.paint_texture_tiles(ui, text_bounds, &texture, operations);
    }

    fn paint_texture_tiles(
        &mut self,
        ui: &egui::Ui,
        text_bounds: egui::Rect,
        texture: &TextSurfacePaintTexture,
        operations: &mut Vec<TextSurfacePaintOperation>,
    ) {
        let max_texture_side = ui.ctx().input(|input| input.max_texture_side).max(1);
        for (tile_bounds, tile) in texture_tiles(rect(text_bounds), texture, max_texture_side) {
            let handle = self.textures.texture_for_rgba(
                ui.ctx(),
                &tile.identity,
                tile.width as usize,
                tile.height as usize,
                &tile.rgba_pixels,
            );
            ui.painter().image(
                handle.id(),
                egui::Rect::from_min_size(
                    egui::pos2(tile_bounds.x as f32, tile_bounds.y as f32),
                    egui::vec2(tile_bounds.width as f32, tile_bounds.height as f32),
                ),
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
            operations.push(TextSurfacePaintOperation {
                layer: EguiTextSurfaceDrawLayer::TextTexture,
                clip_bounds: rect(ui.clip_rect()),
                kind: TextSurfacePaintOperationKind::Texture {
                    bounds: tile_bounds,
                    texture: tile,
                },
            });
        }
    }

    pub(super) fn publish_label(
        ui: &egui::Ui,
        response: &egui::Response,
        text: &str,
        key: &str,
        enabled: bool,
        interactive: bool,
        bounds: egui::Rect,
    ) {
        if interactive {
            publish_labeled_button_accesskit(
                ui,
                response.id,
                text,
                !enabled,
                rect(bounds),
                key,
                AccessKitTargetClass::SearchControl,
            );
        } else {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_role(egui::accesskit::Role::Label);
                node.set_label(text);
                node.set_bounds(egui::accesskit::Rect {
                    x0: bounds.min.x.into(),
                    y0: bounds.min.y.into(),
                    x1: bounds.max.x.into(),
                    y1: bounds.max.y.into(),
                });
            });
        }
    }
}
