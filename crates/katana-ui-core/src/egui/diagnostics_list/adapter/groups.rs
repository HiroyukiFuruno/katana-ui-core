use super::super::types::{
    DiagnosticsListPaintPlan, DiagnosticsListStyle, EguiDiagnosticsListError,
    EguiDiagnosticsListOutput,
};
use super::EguiDiagnosticsListAdapter;
use super::controls::DiagnosticsControl;
use crate::molecule::{
    DiagnosticId, DiagnosticsGroupBy, DiagnosticsList, DiagnosticsListAction,
    DiagnosticsListRenderSnapshot,
};

impl EguiDiagnosticsListAdapter {
    fn group_label(group: &crate::molecule::DiagnosticsGroup, collapsed: bool) -> String {
        format!(
            "{} {} ({})",
            if collapsed { "+" } else { "−" },
            group.key,
            group.count
        )
    }

    pub(super) fn item_top(
        snapshot: &DiagnosticsListRenderSnapshot,
        heights: &[f32],
        target: &DiagnosticId,
        group_height: f32,
    ) -> f32 {
        let mut offset = 0.0;
        if snapshot.options.group_by == DiagnosticsGroupBy::None {
            return snapshot
                .visible
                .visible_ids
                .iter()
                .zip(heights)
                .take_while(|(id, _)| *id != target)
                .map(|(_, height)| height)
                .sum();
        }
        for group in &snapshot.visible.groups {
            offset += group_height;
            for id in &group.item_ids {
                if let Some(index) = snapshot
                    .visible
                    .visible_ids
                    .iter()
                    .position(|visible| visible == id)
                {
                    if id == target {
                        return offset;
                    }
                    offset += heights.get(index).copied().unwrap_or_default();
                }
            }
        }
        offset
    }

    pub(super) fn render_group_headers(
        &mut self,
        ui: &mut egui::Ui,
        plan: &mut DiagnosticsListPaintPlan,
        output: &mut EguiDiagnosticsListOutput,
        diagnostics: &mut DiagnosticsList,
        style: &DiagnosticsListStyle,
        viewport: egui::Rect,
        heights: &[f32],
        scale: f32,
    ) -> Result<(), EguiDiagnosticsListError> {
        let snapshot = diagnostics.render_snapshot();
        if snapshot.options.group_by == DiagnosticsGroupBy::None {
            return Ok(());
        }
        let mut offset = 0.0;
        for group in &snapshot.visible.groups {
            let bounds = egui::Rect::from_min_size(
                egui::pos2(viewport.left(), viewport.top() + offset - self.scroll_y),
                egui::vec2(viewport.width(), style.scope_row_height),
            );
            if bounds.intersects(viewport) {
                let label = Self::group_label(
                    group,
                    snapshot.state.collapsed_group_keys.contains(&group.id),
                );
                self.control(
                    ui,
                    plan,
                    output,
                    diagnostics,
                    style,
                    scale,
                    DiagnosticsControl {
                        bounds: bounds.intersect(viewport),
                        kind: "group",
                        key: &group.id,
                        label: &label,
                        action: Some(DiagnosticsListAction::ToggleGroup(group.id.clone())),
                    },
                )?;
            }
            offset += style.scope_row_height;
            for id in &group.item_ids {
                if let Some(index) = snapshot
                    .visible
                    .visible_ids
                    .iter()
                    .position(|visible| visible == id)
                {
                    offset += heights.get(index).copied().unwrap_or_default();
                }
            }
        }
        Ok(())
    }

    pub(super) fn render_bulk_rows(
        &mut self,
        plan: &mut DiagnosticsListPaintPlan,
        viewport: egui::Rect,
        diagnostics: &DiagnosticsList,
        style: &DiagnosticsListStyle,
        scale: f32,
    ) -> Result<(), EguiDiagnosticsListError> {
        let snapshot = diagnostics.render_snapshot();
        for (index, item) in snapshot.items.iter().enumerate() {
            let bounds = egui::Rect::from_min_size(
                egui::pos2(
                    viewport.left(),
                    viewport.top() + index as f32 * style.row_height - self.scroll_y,
                ),
                egui::vec2(viewport.width(), style.row_height),
            );
            if !bounds.intersects(viewport) {
                continue;
            }
            let status = if !snapshot.visible.visible_ids.contains(&item.id) {
                "対象外"
            } else if item.quickfix.is_none() {
                "修正なし"
            } else {
                "適用対象"
            };
            self.paint_text(
                plan,
                bounds.intersect(viewport),
                &format!("{status}: {} ({})", item.message, item.id.as_str()),
                style,
                scale,
            )?;
        }
        Ok(())
    }
}
