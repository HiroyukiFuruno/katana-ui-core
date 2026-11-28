//! Visible diagnostic rows and their retained layout.
use super::super::types::{
    DiagnosticsListPaintPlan, EguiDiagnosticsListError, EguiDiagnosticsListOutput,
};
use super::{DiagnosticsRenderLayout, EguiDiagnosticsListAdapter};
use crate::molecule::{DiagnosticItem, DiagnosticsList};

pub(super) struct DiagnosticRow<'a> {
    pub plan: &'a mut DiagnosticsListPaintPlan,
    pub output: &'a mut EguiDiagnosticsListOutput,
    pub diagnostics: &'a mut DiagnosticsList,
    pub item: &'a DiagnosticItem,
    pub layout: DiagnosticsRenderLayout<'a>,
    pub bounds: egui::Rect,
    pub expanded: bool,
    pub selected: bool,
}

impl EguiDiagnosticsListAdapter {
    pub(super) fn render_items(
        &mut self,
        ui: &mut egui::Ui,
        plan: &mut DiagnosticsListPaintPlan,
        output: &mut EguiDiagnosticsListOutput,
        layout: DiagnosticsRenderLayout<'_>,
        diagnostics: &mut DiagnosticsList,
    ) -> Result<(), EguiDiagnosticsListError> {
        let snapshot = diagnostics.render_snapshot();
        for (index, item) in snapshot.visible_items() {
            let id = &item.id;
            let height = layout
                .row_heights
                .get(index)
                .copied()
                .unwrap_or(layout.style.row_height);
            let top = layout.header.bottom()
                + Self::item_top(
                    &snapshot,
                    layout.row_heights,
                    id,
                    layout.style.scope_row_height,
                )
                - self.scroll_y;
            let bounds = egui::Rect::from_min_size(
                egui::pos2(layout.surface.left(), top),
                egui::vec2(layout.surface.width(), height),
            );
            if bounds.intersects(layout.viewport) {
                self.render_row(
                    ui,
                    &mut DiagnosticRow {
                        plan,
                        output,
                        diagnostics,
                        item,
                        layout,
                        bounds,
                        expanded: snapshot.state.expanded_ids.contains(id),
                        selected: snapshot.state.selected_id.as_ref() == Some(id),
                    },
                )?;
            }
        }
        Ok(())
    }
}
