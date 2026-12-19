use super::{
    EguiStatusBarAdapter, EguiStatusBarOutput, RgbaTextureCache, StatusBar, StatusBarAction,
    StatusBarPaint, StatusBarPaintOperation, StatusBarPaintOperationKind, StatusBarPaintPlan,
    StatusBarPaintTexture, rgba_texture_tiles,
};

impl EguiStatusBarAdapter {
    pub(in super::super) fn close_popover(
        &mut self,
        ui: &egui::Ui,
        status: &mut StatusBar,
        id: &str,
        out: &mut EguiStatusBarOutput,
    ) {
        out.events
            .extend(status.apply_action(&StatusBarAction::ClosePopover { id: id.into() }));
        ui.memory_mut(|memory| memory.request_focus(self.id.with(id)));
    }
}

pub(super) fn paint_overlay_tiles(
    ui: &egui::Ui,
    textures: &mut RgbaTextureCache,
    bounds: egui::Rect,
    texture: &StatusBarPaintTexture,
    max_texture_side: usize,
    paint_plan: &mut StatusBarPaintPlan,
) {
    let bounds = StatusBarPaint::ui_rect(bounds);
    for (tile_bounds, tile) in rgba_texture_tiles(
        bounds,
        &texture.identity,
        texture.width,
        texture.height,
        &texture.rgba_pixels,
        max_texture_side,
    ) {
        let handle = textures.texture_for_rgba(
            ui.ctx(),
            &tile.identity,
            tile.width as usize,
            tile.height as usize,
            &tile.rgba_pixels,
        );
        let rect = egui::Rect::from_min_size(
            egui::pos2(tile_bounds.x as f32, tile_bounds.y as f32),
            egui::vec2(tile_bounds.width as f32, tile_bounds.height as f32),
        );
        ui.painter().image(
            handle.id(),
            rect,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
        paint_plan.operations.push(StatusBarPaintOperation {
            clip_bounds: bounds,
            kind: StatusBarPaintOperationKind::Texture {
                bounds: tile_bounds,
                texture: StatusBarPaintTexture {
                    identity: tile.identity,
                    width: tile.width,
                    height: tile.height,
                    rgba_pixels: tile.rgba_pixels,
                },
            },
        });
    }
}
