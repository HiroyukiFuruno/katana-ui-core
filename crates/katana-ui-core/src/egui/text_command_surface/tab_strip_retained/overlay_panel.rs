mod rows;

use super::support::TabStripOverlayPanel;
use super::{
    OVERLAY_PADDING_PX, OVERLAY_ROW_HEIGHT_PX, OVERLAY_SEPARATOR_HEIGHT_PX, TabStripMenuEntry,
    TabStripPaintOperation, TabStripRetainedError, TabStripRetainedState,
};

impl TabStripRetainedState {
    pub(super) fn render_overlay_panel(
        &mut self,
        ui: &mut egui::Ui,
        entries: &[TabStripMenuEntry],
        route_prefix: &str,
        position: egui::Pos2,
        depth: usize,
        expanded_submenu: Option<usize>,
        operations: &mut Vec<TabStripPaintOperation>,
    ) -> Result<TabStripOverlayPanel, TabStripRetainedError> {
        let height = OVERLAY_PADDING_PX * 2.0
            + entries
                .iter()
                .map(|entry| {
                    if entry.separator {
                        OVERLAY_SEPARATOR_HEIGHT_PX
                    } else {
                        OVERLAY_ROW_HEIGHT_PX
                    }
                })
                .sum::<f32>();
        let area_id = self
            .routes
            .interaction_id(ui.scope_id(), route_prefix)
            .with(("tab-strip-overlay", depth));
        let parent_enabled = ui.is_enabled();
        crate::egui::measured_area::initialize(
            ui.ctx(),
            area_id,
            egui::Rect::from_min_size(position, egui::vec2(super::OVERLAY_WIDTH_PX, height)),
        );
        let response = egui::Area::new(area_id)
            .order(egui::Order::Foreground)
            .constrain(false)
            .fixed_pos(position)
            .enabled(parent_enabled)
            .show(ui.ctx(), |menu_ui| {
                self.render_panel_contents(
                    menu_ui,
                    entries,
                    route_prefix,
                    height,
                    area_id,
                    expanded_submenu,
                    operations,
                )
            });
        response.inner
    }
    fn render_panel_contents(
        &mut self,
        menu_ui: &mut egui::Ui,
        entries: &[TabStripMenuEntry],
        route_prefix: &str,
        height: f32,
        area_id: egui::Id,
        expanded_submenu: Option<usize>,
        operations: &mut Vec<TabStripPaintOperation>,
    ) -> Result<TabStripOverlayPanel, TabStripRetainedError> {
        let bounds = rows::panel_background(menu_ui, height, operations);
        let mut y = bounds.min.y + OVERLAY_PADDING_PX;
        let mut open_submenu = None;
        let mut closed = false;
        let mut row_positions = Vec::with_capacity(entries.len());
        for (index, entry) in entries.iter().enumerate() {
            if entry.separator {
                rows::paint_separator(menu_ui, bounds, y, operations);
                row_positions.push(y);
                y += OVERLAY_SEPARATOR_HEIGHT_PX;
                continue;
            }
            let (row_closed, row_opened) = self.render_panel_row(
                menu_ui,
                operations,
                rows::PanelRow {
                    entry,
                    index,
                    route_prefix,
                    bounds,
                    y,
                    area_id,
                    expanded_submenu,
                },
            )?;
            closed |= row_closed;
            if row_opened {
                open_submenu = Some(index);
            }
            row_positions.push(y);
            y += OVERLAY_ROW_HEIGHT_PX;
        }
        Ok(TabStripOverlayPanel {
            bounds,
            row_positions,
            open_submenu,
            closed,
        })
    }
}

#[cfg(test)]
#[path = "overlay_panel_tests.rs"]
mod tests;
