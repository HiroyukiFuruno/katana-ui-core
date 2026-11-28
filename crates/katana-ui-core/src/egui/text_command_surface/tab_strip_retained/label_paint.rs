mod surface;

use super::support::ui_rect;
use super::tab_paint::paint_texture_tiled;
use super::{
    ICON_SIZE_PX, PRIMARY_TEXT_RGBA, RGBA_ALPHA_INDEX, RgbaColor, TAB_GAP_PX, TAB_PADDING_PX,
    TRAILING_CONTROL_WIDTH_PX, TabStripIcon, TabStripLabelRender, TabStripLabelRenderRequest,
    TabStripPaintOperation, TabStripPaintOperationKind, TabStripPaintTexture,
    TabStripRetainedError, TabStripRetainedState, TabStripTrailingControl, UiSvgRasterRequest,
};
use sha2::{Digest, Sha256};

const GROUP_MARKER_WIDTH_PX: f32 = 3.0;

fn label_bounds(x: f32, width: f32, bounds: egui::Rect) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(x, bounds.min.y + TAB_GAP_PX),
        egui::vec2(width, (bounds.height() - TAB_GAP_PX * 2.0).max(1.0)),
    )
}

impl TabStripRetainedState {
    pub(super) fn render_label(
        &mut self,
        ui: &mut egui::Ui,
        operations: &mut Vec<TabStripPaintOperation>,
        request: TabStripLabelRenderRequest<'_>,
    ) -> Result<TabStripLabelRender, TabStripRetainedError> {
        let raster = self
            .rasterizer
            .rasterize(request.text, ui.ctx().pixels_per_point())
            .map_err(TabStripRetainedError::Raster)?;
        let width = raster.width as f32 + TAB_PADDING_PX * 2.0;
        let rect = label_bounds(request.x, width, request.bounds);
        let response = self.interact_label(
            ui,
            &request.path,
            &request.text.value,
            rect,
            request.draggable,
            request.interaction.route_path.as_deref(),
        )?;
        let drag_started = request.draggable && response.drag_started();
        let drag_stopped = request.draggable && response.drag_stopped();
        let raster_fingerprint = hex::encode(Sha256::digest(&raster.rgba_pixels));
        let has_text = raster.width > 0 && raster.height > 0;
        let texture = TabStripPaintTexture {
            identity: format!("tab-strip:{}:{raster_fingerprint}", request.path),
            width: raster.width,
            height: raster.height,
            rgba_pixels: raster.rgba_pixels,
        };
        self.paint_label_surface(
            ui,
            operations,
            rect,
            request.bounds,
            request.active,
            request.background_color,
            request.marker_color,
        );
        self.paint_label_texture(ui, operations, rect, request.bounds, texture, has_text);
        if request.active && *request.active_reveal_pending {
            response.scroll_to_me(Some(egui::Align::Center));
            *request.active_reveal_pending = false;
        }
        Ok(TabStripLabelRender {
            advance: width + TAB_GAP_PX,
            secondary_clicked: response.secondary_clicked(),
            drag_started,
            drag_stopped,
            bounds: rect,
        })
    }

    fn interact_label(
        &mut self,
        ui: &mut egui::Ui,
        path: &str,
        text: &str,
        rect: egui::Rect,
        draggable: bool,
        route_path: Option<&str>,
    ) -> Result<egui::Response, TabStripRetainedError> {
        let response = ui.interact(
            rect,
            self.routes.interaction_id(ui.scope_id(), path),
            if draggable {
                egui::Sense::click_and_drag()
            } else {
                egui::Sense::click()
            },
        );
        self.route_label_response(ui, &response, route_path, text, path, rect, draggable)?;
        Ok(response)
    }

    pub(super) fn render_tab_trailing_control(
        &mut self,
        ui: &mut egui::Ui,
        control: TabStripTrailingControl<'_>,
        x: &mut f32,
        bounds: egui::Rect,
        operations: &mut Vec<TabStripPaintOperation>,
    ) -> Result<(), TabStripRetainedError> {
        let rect = label_bounds(*x, TRAILING_CONTROL_WIDTH_PX, bounds);
        let response = ui.interact(
            rect,
            self.routes.interaction_id(ui.scope_id(), &control.path),
            egui::Sense::click(),
        );
        self.routes.register_response(
            &control.path,
            response.id,
            ui_rect(rect),
            &control.presentation.accessibility_label.value,
            false,
        );
        self.publish_response_accesskit(ui, response.id);
        self.forward_response_activation(ui, &response)?;
        response.on_hover_text(&control.presentation.tooltip.value);
        let texture = self.raster_icon(
            if control.tab.capabilities.pinned {
                TabStripIcon::Pin
            } else {
                TabStripIcon::Close
            },
            RgbaColor::new(
                PRIMARY_TEXT_RGBA[0],
                PRIMARY_TEXT_RGBA[1],
                PRIMARY_TEXT_RGBA[2],
                PRIMARY_TEXT_RGBA[RGBA_ALPHA_INDEX],
            ),
        )?;
        paint_texture_tiled(
            ui.painter(),
            ui.ctx(),
            &mut self.textures,
            ui_rect(rect),
            &texture,
        );
        operations.push(TabStripPaintOperation {
            clip_bounds: ui_rect(bounds),
            kind: TabStripPaintOperationKind::Texture {
                bounds: ui_rect(rect),
                texture,
            },
        });
        *x += TRAILING_CONTROL_WIDTH_PX + TAB_GAP_PX;
        Ok(())
    }

    pub(super) fn raster_icon(
        &mut self,
        icon: TabStripIcon,
        color: RgbaColor,
    ) -> Result<TabStripPaintTexture, TabStripRetainedError> {
        let raster = self
            .svg_rasterizer
            .rasterize(&UiSvgRasterRequest {
                icon: icon.icon_props(),
                width_px: ICON_SIZE_PX,
                height_px: ICON_SIZE_PX,
                color,
            })
            .map_err(TabStripRetainedError::Svg)?;
        Ok(TabStripPaintTexture {
            identity: format!("tab-strip-icon:{}", raster.metadata.cache_key),
            width: raster.width_px,
            height: raster.height_px,
            rgba_pixels: raster.rgba_unmultiplied,
        })
    }
}

#[cfg(test)]
#[path = "label_paint_tests.rs"]
mod tests;
