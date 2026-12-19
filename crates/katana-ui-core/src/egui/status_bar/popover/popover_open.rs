use super::{
    AnchorKind, Digest, EguiStatusBarAdapter, EguiStatusBarError, POPOVER_BODY_RGBA,
    POPOVER_LINE_HEIGHT_PX, POPOVER_OFFSET_PX, POPOVER_TITLE_RGBA, Placement, PlacementConsumer,
    PlacementEngine, PlacementRequest, PlatformTextRasterRequest, RGBA_CHANNEL_COUNT, Rect, Sha256,
    Size, StatusBar, StatusBarPaint, StatusBarPaintPlan, StatusBarPaintTexture,
    StatusBarRenderStyle, UiNodeId, UiTextSpan, UiTextSpanStyle, paint_overlay_tiles,
};

impl EguiStatusBarAdapter {
    pub(in super::super) fn paint_open_popover(
        &mut self,
        ui: &egui::Ui,
        status: &StatusBar,
        paint_plan: &mut StatusBarPaintPlan,
    ) -> Result<(), EguiStatusBarError> {
        let Some((id, anchor, title, body)) = self.open_popover_content(status) else {
            return Ok(());
        };
        let (title_size, title_texture) = self.rasterize_overlay(ui, &title, POPOVER_TITLE_RGBA)?;
        let (body_size, body_texture) = self.rasterize_overlay(ui, &body, POPOVER_BODY_RGBA)?;
        let frame = egui::Frame::popup(ui.style());
        let viewport = ui.clip_rect();
        let panel_size = popover_panel_size(ui, &frame, title_size, body_size);
        let position = popover_position(&id, anchor, panel_size, viewport);
        let texture_cache = &mut self.textures;
        let parent_enabled = ui.is_enabled();
        let area_id = self.id.with(("popover", id.as_str()));
        let panel_bounds = egui::Rect::from_min_size(position, panel_size);
        crate::egui::measured_area::initialize(ui.ctx(), area_id, panel_bounds);
        egui::Area::new(area_id)
            .order(egui::Order::Foreground)
            .default_size(panel_size)
            .constrain_to(viewport)
            .fixed_pos(position)
            .enabled(parent_enabled)
            .show(ui.ctx(), |ui| {
                frame
                    .show(ui, |ui| {
                        let title = ui.allocate_exact_size(title_size, egui::Sense::hover()).0;
                        let body = ui.allocate_exact_size(body_size, egui::Sense::hover()).0;
                        let max_texture_side =
                            ui.ctx().input(|input| input.max_texture_side).max(1);
                        paint_overlay_tiles(
                            ui,
                            texture_cache,
                            title,
                            &title_texture,
                            max_texture_side,
                            paint_plan,
                        );
                        paint_overlay_tiles(
                            ui,
                            texture_cache,
                            body,
                            &body_texture,
                            max_texture_side,
                            paint_plan,
                        );
                    })
                    .inner
            });
        Ok(())
    }

    pub(super) fn open_popover_content(
        &self,
        status: &StatusBar,
    ) -> Option<(String, egui::Rect, String, String)> {
        let id = status.state().open_popover()?.to_owned();
        let segment = status
            .segments()
            .iter()
            .find(|segment| segment.id() == id)?;
        let spec = segment.popover_spec()?;
        let anchor = self.segment_bounds.get(id.as_str()).copied()?;
        Some((id, anchor, spec.title().to_owned(), spec.body().to_owned()))
    }

    pub(super) fn rasterize_overlay(
        &mut self,
        ui: &egui::Ui,
        text: &str,
        color_rgba: [u8; RGBA_CHANNEL_COUNT],
    ) -> Result<(egui::Vec2, StatusBarPaintTexture), EguiStatusBarError> {
        let scale = ui.ctx().pixels_per_point();
        let style = StatusBarRenderStyle::standard();
        let raster = self.text_rasterizer.rasterize(&PlatformTextRasterRequest {
            spans: UiTextSpan::emoji_marked_spans(
                text,
                UiTextSpanStyle {
                    color_rgba,
                    ..UiTextSpanStyle::default()
                },
            ),
            font: style.font,
            fallback_color_rgba: color_rgba,
            line_height_px: POPOVER_LINE_HEIGHT_PX,
            max_width_px: None,
            scale_factor: scale,
        })?;
        let pixels: Vec<u8> = raster.rgba_pixels.iter().flatten().copied().collect();
        let identity = format!(
            concat!("status-bar-overlay:", "{}"),
            hex::encode(Sha256::digest(&pixels))
        );
        let texture = StatusBarPaintTexture {
            identity,
            width: raster.width as u32,
            height: raster.height as u32,
            rgba_pixels: pixels,
        };
        Ok((
            egui::vec2(raster.width as f32, raster.height as f32),
            texture,
        ))
    }
}

pub(super) fn popover_panel_size(
    ui: &egui::Ui,
    frame: &egui::Frame,
    title_size: egui::Vec2,
    body_size: egui::Vec2,
) -> egui::Vec2 {
    let frame_margin = frame.total_margin().sum();
    egui::vec2(
        title_size.x.max(body_size.x) + frame_margin.x,
        title_size.y + ui.style().spacing.item_spacing.y + body_size.y + frame_margin.y,
    )
}

pub(super) fn popover_position(
    id: &str,
    anchor: egui::Rect,
    panel_size: egui::Vec2,
    viewport: egui::Rect,
) -> egui::Pos2 {
    let request = PlacementRequest::new(
        AnchorKind::node_rect(UiNodeId::new(id), placement_rect(anchor)),
        Placement::BottomStart,
        Size::new(
            panel_size.x.ceil().max(1.0) as u32,
            panel_size.y.ceil().max(1.0) as u32,
        ),
        placement_rect(viewport),
    )
    .offset(POPOVER_OFFSET_PX.round() as i32);
    let placement = PlacementEngine::resolve_for(PlacementConsumer::Popover, &request);
    egui::pos2(placement.position.x as f32, placement.position.y as f32)
}

pub(super) fn placement_rect(rect: egui::Rect) -> Rect {
    let rect = StatusBarPaint::ui_rect(rect);
    Rect::new(rect.x, rect.y, rect.width, rect.height)
}
