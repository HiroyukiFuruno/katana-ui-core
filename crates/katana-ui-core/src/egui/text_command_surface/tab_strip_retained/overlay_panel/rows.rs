use super::super::support::ui_rect;
use super::super::{
    CHECKMARK_INSET_PX, CORNER_RADIUS_PX, OVERLAY_BACKGROUND_RGBA, OVERLAY_PADDING_PX,
    OVERLAY_ROW_HEIGHT_PX, OVERLAY_SEPARATOR_RGBA, OVERLAY_SWATCH_GAP_PX, OVERLAY_SWATCH_INSET_PX,
    OVERLAY_WIDTH_PX, PRIMARY_TEXT_RGBA, RGBA_ALPHA_INDEX, SELECTION_RGBA, TabStripMenuEntry,
    TabStripPaintOperation, TabStripPaintOperationKind, TabStripRetainedError,
    TabStripRetainedState,
};

pub(super) struct PanelRow<'a> {
    pub(super) entry: &'a TabStripMenuEntry,
    pub(super) index: usize,
    pub(super) route_prefix: &'a str,
    pub(super) bounds: egui::Rect,
    pub(super) y: f32,
    pub(super) area_id: egui::Id,
    pub(super) expanded_submenu: Option<usize>,
}
impl TabStripRetainedState {
    pub(super) fn render_panel_row(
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
    fn panel_row_response(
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
    fn route_panel_row(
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
pub(super) fn panel_background(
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
pub(super) fn paint_separator(
    menu_ui: &egui::Ui,
    bounds: egui::Rect,
    y: f32,
    operations: &mut Vec<TabStripPaintOperation>,
) {
    let separator = egui::Rect::from_min_size(
        egui::pos2(
            bounds.min.x + OVERLAY_PADDING_PX,
            y + OVERLAY_SWATCH_INSET_PX,
        ),
        egui::vec2(bounds.width() - OVERLAY_PADDING_PX * 2.0, 1.0),
    );
    menu_ui.painter().rect_filled(
        separator,
        0.0,
        egui::Color32::from_rgb(
            OVERLAY_SEPARATOR_RGBA[0],
            OVERLAY_SEPARATOR_RGBA[1],
            OVERLAY_SEPARATOR_RGBA[2],
        ),
    );
    operations.push(TabStripPaintOperation {
        clip_bounds: ui_rect(bounds),
        kind: TabStripPaintOperationKind::Fill {
            bounds: ui_rect(separator),
            color_rgba: OVERLAY_SEPARATOR_RGBA,
        },
    });
}
fn paint_row_decoration(
    menu_ui: &egui::Ui,
    bounds: egui::Rect,
    row: egui::Rect,
    entry: &TabStripMenuEntry,
    response: &egui::Response,
    operations: &mut Vec<TabStripPaintOperation>,
) {
    let row_color = if response.hovered() && entry.enabled {
        SELECTION_RGBA
    } else {
        OVERLAY_BACKGROUND_RGBA
    };
    menu_ui.painter().rect_filled(
        row,
        CORNER_RADIUS_PX,
        egui::Color32::from_rgba_unmultiplied(
            row_color[0],
            row_color[1],
            row_color[2],
            row_color[RGBA_ALPHA_INDEX],
        ),
    );
    operations.push(TabStripPaintOperation {
        clip_bounds: ui_rect(bounds),
        kind: TabStripPaintOperationKind::Fill {
            bounds: ui_rect(row),
            color_rgba: row_color,
        },
    });
    if entry.checked {
        let check = egui::Rect::from_center_size(
            egui::pos2(row.max.x - CHECKMARK_INSET_PX, row.center().y),
            egui::vec2(OVERLAY_SWATCH_GAP_PX, OVERLAY_SWATCH_GAP_PX),
        );
        menu_ui.painter().rect_filled(
            check,
            1.0,
            egui::Color32::from_rgb(
                PRIMARY_TEXT_RGBA[0],
                PRIMARY_TEXT_RGBA[1],
                PRIMARY_TEXT_RGBA[2],
            ),
        );
        operations.push(TabStripPaintOperation {
            clip_bounds: ui_rect(bounds),
            kind: TabStripPaintOperationKind::Fill {
                bounds: ui_rect(check),
                color_rgba: PRIMARY_TEXT_RGBA,
            },
        });
    }
}
