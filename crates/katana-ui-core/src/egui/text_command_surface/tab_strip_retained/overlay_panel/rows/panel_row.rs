use super::{
    OVERLAY_BACKGROUND_RGBA, OVERLAY_PADDING_PX, OVERLAY_ROW_HEIGHT_PX, OVERLAY_SWATCH_INSET_PX,
    OVERLAY_WIDTH_PX, PanelRow, TabStripMenuEntry, TabStripPaintOperation,
    TabStripPaintOperationKind, TabStripRetainedError, TabStripRetainedState, paint_row_decoration,
    ui_rect,
};

impl TabStripRetainedState {
    pub(in super::super) fn render_panel_row(
        &mut self,
        menu_ui: &mut egui::Ui,
        operations: &mut Vec<TabStripPaintOperation>,
        request: PanelRow<'_>,
    ) -> Result<(bool, bool), TabStripRetainedError> {
        let (row, response) = self.panel_row_response(menu_ui, &request);
        let PanelRow {
            entry,
            index,
            route_prefix,
            bounds,
            y: _,
            area_id: _,
            expanded_submenu,
        } = request;
        paint_row_decoration(menu_ui, bounds, row, entry, &response, operations);
        let route_path = format!("{route_prefix}-{index}");
        let (closed, mut opened) = self.route_panel_row(
            menu_ui,
            entry,
            &route_path,
            row,
            &response,
            expanded_submenu == Some(index),
        )?;
        self.paint_overlay_label(
            menu_ui,
            operations,
            bounds,
            &entry.label,
            row,
            route_prefix,
            index,
        )?;
        if entry.enabled
            && !entry.children.is_empty()
            && response.hovered()
            && menu_ui.input(|input| {
                input
                    .events
                    .iter()
                    .any(|event| matches!(event, egui::Event::PointerMoved(_)))
            })
        {
            opened = true;
        }
        Ok((closed, opened))
    }

    pub(super) fn panel_row_response(
        &self,
        menu_ui: &mut egui::Ui,
        request: &PanelRow<'_>,
    ) -> (egui::Rect, egui::Response) {
        let row = egui::Rect::from_min_size(
            egui::pos2(request.bounds.min.x + OVERLAY_PADDING_PX, request.y),
            egui::vec2(
                request.bounds.width() - OVERLAY_PADDING_PX * 2.0,
                OVERLAY_ROW_HEIGHT_PX,
            ),
        );
        let response = menu_ui.interact(
            row,
            self.routes.interaction_id(
                request.area_id,
                &format!("{}-{}", request.route_prefix, request.index),
            ),
            if request.entry.enabled {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            },
        );
        (row, response)
    }

    pub(super) fn route_panel_row(
        &mut self,
        menu_ui: &egui::Ui,
        entry: &TabStripMenuEntry,
        route_path: &str,
        row: egui::Rect,
        response: &egui::Response,
        expanded: bool,
    ) -> Result<(bool, bool), TabStripRetainedError> {
        let mut closed = false;
        let mut opened = false;
        if entry.operation.is_some() {
            self.routes.register_response(
                route_path,
                response.id,
                ui_rect(row),
                &entry.accessibility_label.value,
                !entry.enabled,
            );
            self.publish_response_accesskit(menu_ui, response.id);
            menu_ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_expanded(expanded);
            });
            if self.forward_response_activation(menu_ui, response)? {
                closed = true;
            }
        } else if !entry.children.is_empty() {
            self.routes.register_submenu_response(
                route_path,
                response.id,
                ui_rect(row),
                &entry.accessibility_label.value,
                !entry.enabled,
            );
            self.publish_response_accesskit(menu_ui, response.id);
            menu_ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_expanded(expanded);
            });
            if self.response_is_activated(menu_ui, response) {
                opened = true;
            }
        }
        Ok((closed, opened))
    }
}

pub(in super::super) fn panel_background(
    menu_ui: &mut egui::Ui,
    height: f32,
    operations: &mut Vec<TabStripPaintOperation>,
) -> egui::Rect {
    let (bounds, _) =
        menu_ui.allocate_exact_size(egui::vec2(OVERLAY_WIDTH_PX, height), egui::Sense::empty());
    menu_ui.painter().rect_filled(
        bounds,
        OVERLAY_SWATCH_INSET_PX,
        egui::Color32::from_rgb(
            OVERLAY_BACKGROUND_RGBA[0],
            OVERLAY_BACKGROUND_RGBA[1],
            OVERLAY_BACKGROUND_RGBA[2],
        ),
    );
    operations.push(TabStripPaintOperation {
        clip_bounds: ui_rect(bounds),
        kind: TabStripPaintOperationKind::Fill {
            bounds: ui_rect(bounds),
            color_rgba: OVERLAY_BACKGROUND_RGBA,
        },
    });
    bounds
}
