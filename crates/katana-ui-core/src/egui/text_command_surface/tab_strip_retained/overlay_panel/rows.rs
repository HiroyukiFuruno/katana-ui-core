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

#[path = "rows/panel_row.rs"]
mod panel_row;
pub(super) use panel_row::panel_background;
