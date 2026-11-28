use super::super::tab_strip_projection_lease::TabStripSwatchTarget;
use super::support::ui_rect;
use super::{
    CORNER_RADIUS_PX, OVERLAY_PADDING_PX, OVERLAY_SWATCH_SIZE_PX, TabStripGroupDescriptor,
    TabStripPaintOperation, TabStripPaintOperationKind, TabStripRetainedError,
    TabStripRetainedState,
};

impl TabStripRetainedState {
    pub(super) fn render_popup_swatches(
        &mut self,
        ui: &egui::Ui,
        path: &str,
        area_id: egui::Id,
        group: &TabStripGroupDescriptor,
        bounds: egui::Rect,
        y: f32,
        can_batch: bool,
        operations: &mut Vec<TabStripPaintOperation>,
    ) -> Result<(bool, Vec<TabStripSwatchTarget>), TabStripRetainedError> {
        let mut activated = false;
        let mut swatches = Vec::new();
        let mut x = bounds.min.x + OVERLAY_PADDING_PX;
        for (index, swatch) in group.swatches.iter().enumerate() {
            let rect = egui::Rect::from_min_size(
                egui::pos2(x, y),
                egui::vec2(OVERLAY_SWATCH_SIZE_PX, OVERLAY_SWATCH_SIZE_PX),
            );
            let path = format!("{path}-popup-swatch-{index}");
            let response = ui.interact(
                rect,
                self.routes.interaction_id(area_id, &path),
                egui::Sense::click(),
            );
            self.routes.register_response(
                &path,
                response.id,
                ui_rect(rect),
                swatch
                    .accessibility_label
                    .as_ref()
                    .map_or("", |value| value.value.as_str()),
                false,
            );
            self.publish_response_accesskit(ui, response.id);
            if can_batch && self.response_is_activated(ui, &response) {
                swatches.push(swatch.target.clone());
                activated = true;
            } else {
                activated |= self.forward_response_activation(ui, &response)?;
            }
            Self::paint_popup_swatch(ui, rect, bounds, swatch.display_color, operations);
            x += OVERLAY_SWATCH_SIZE_PX + OVERLAY_PADDING_PX;
        }
        Ok((activated, swatches))
    }

    fn paint_popup_swatch(
        ui: &egui::Ui,
        rect: egui::Rect,
        bounds: egui::Rect,
        color: crate::molecule::RgbaColor,
        operations: &mut Vec<TabStripPaintOperation>,
    ) {
        ui.painter().rect_filled(
            rect,
            CORNER_RADIUS_PX,
            egui::Color32::from_rgba_unmultiplied(color.red, color.green, color.blue, color.alpha),
        );
        operations.push(TabStripPaintOperation {
            clip_bounds: ui_rect(bounds),
            kind: TabStripPaintOperationKind::Fill {
                bounds: ui_rect(rect),
                color_rgba: [color.red, color.green, color.blue, color.alpha],
            },
        });
    }
}
