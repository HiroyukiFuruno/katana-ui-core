use super::super::{
    ACTIVE_TAB_RGBA, CORNER_RADIUS_PX, INACTIVE_TAB_RGBA, RGBA_ALPHA_INDEX, RgbaColor,
    TAB_PADDING_PX, TabStripPaintOperation, TabStripPaintOperationKind, TabStripPaintTexture,
    TabStripRetainedError, TabStripRetainedState,
};
use super::{GROUP_MARKER_WIDTH_PX, paint_texture_tiled, ui_rect};
impl TabStripRetainedState {
    pub(in super::super) fn route_label_response(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        route_path: Option<&str>,
        text: &str,
        path: &str,
        rect: egui::Rect,
        draggable: bool,
    ) -> Result<(), TabStripRetainedError> {
        if let Some(route_path) = route_path {
            self.routes
                .register_response(route_path, response.id, ui_rect(rect), text, false);
            self.publish_response_accesskit(ui, response.id);
            if !(draggable && (response.drag_started() || response.drag_stopped()))
                && !response.dragged()
            {
                self.forward_response_activation(ui, response)?;
            }
        } else {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                /* WHY: 二次ボタンmenu用のsenseがあっても、非操作labelへAX操作を残さない。 */
                node.clear_actions();
                node.set_role(egui::accesskit::Role::Label);
                node.set_label(text);
                node.set_bounds(egui::accesskit::Rect {
                    x0: rect.min.x.into(),
                    y0: rect.min.y.into(),
                    x1: rect.max.x.into(),
                    y1: rect.max.y.into(),
                });
            });
            crate::egui::text_command_surface::accesskit_evidence::record_custom(
                ui.ctx(), response.id, ui_rect(rect), text, true, path,
                crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::TabStripControl,
            );
        }
        Ok(())
    }
    pub(in super::super) fn paint_label_surface(
        &mut self,
        ui: &egui::Ui,
        operations: &mut Vec<TabStripPaintOperation>,
        rect: egui::Rect,
        bounds: egui::Rect,
        active: bool,
        background_color: Option<RgbaColor>,
        marker_color: Option<RgbaColor>,
    ) {
        let background = if let Some(color) = background_color {
            [color.red, color.green, color.blue, color.alpha]
        } else if active {
            ACTIVE_TAB_RGBA
        } else {
            INACTIVE_TAB_RGBA
        };
        ui.painter().rect_filled(
            rect,
            CORNER_RADIUS_PX,
            egui::Color32::from_rgba_unmultiplied(
                background[0],
                background[1],
                background[2],
                background[RGBA_ALPHA_INDEX],
            ),
        );
        operations.push(TabStripPaintOperation {
            clip_bounds: ui_rect(bounds),
            kind: TabStripPaintOperationKind::Fill {
                bounds: ui_rect(rect),
                color_rgba: background,
            },
        });
        Self::paint_label_marker(ui, operations, rect, bounds, marker_color);
    }
    fn paint_label_marker(
        ui: &egui::Ui,
        operations: &mut Vec<TabStripPaintOperation>,
        rect: egui::Rect,
        bounds: egui::Rect,
        marker_color: Option<RgbaColor>,
    ) {
        if let Some(color) = marker_color {
            let marker = egui::Rect::from_min_size(
                rect.min,
                egui::vec2(GROUP_MARKER_WIDTH_PX, rect.height()),
            );
            ui.painter().rect_filled(
                marker,
                0.0,
                egui::Color32::from_rgba_unmultiplied(
                    color.red,
                    color.green,
                    color.blue,
                    color.alpha,
                ),
            );
            operations.push(TabStripPaintOperation {
                clip_bounds: ui_rect(bounds),
                kind: TabStripPaintOperationKind::Fill {
                    bounds: ui_rect(marker),
                    color_rgba: [color.red, color.green, color.blue, color.alpha],
                },
            });
        }
    }
    pub(in super::super) fn paint_label_texture(
        &mut self,
        ui: &egui::Ui,
        operations: &mut Vec<TabStripPaintOperation>,
        rect: egui::Rect,
        bounds: egui::Rect,
        texture: TabStripPaintTexture,
        has_text: bool,
    ) {
        let label_rect = egui::Rect::from_min_size(
            egui::pos2(
                rect.min.x + TAB_PADDING_PX,
                rect.center().y - texture.height as f32 / 2.0,
            ),
            egui::vec2(texture.width as f32, texture.height as f32),
        );
        if has_text {
            paint_texture_tiled(
                ui.painter(),
                ui.ctx(),
                &mut self.textures,
                ui_rect(label_rect),
                &texture,
            );
            operations.push(TabStripPaintOperation {
                clip_bounds: ui_rect(bounds),
                kind: TabStripPaintOperationKind::Texture {
                    bounds: ui_rect(label_rect),
                    texture,
                },
            });
        }
    }
}
