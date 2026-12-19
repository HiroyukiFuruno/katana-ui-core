use super::{
    DiagnosticsControl, DiagnosticsList, DiagnosticsListAction, DiagnosticsListPaintPlan,
    DiagnosticsListStyle, EguiDiagnosticsListAdapter, EguiDiagnosticsListError,
    EguiDiagnosticsListOutput,
};

impl EguiDiagnosticsListAdapter {
    pub(super) fn render_bulk_controls(
        &mut self,
        ui: &mut egui::Ui,
        plan: &mut DiagnosticsListPaintPlan,
        output: &mut EguiDiagnosticsListOutput,
        diagnostics: &mut DiagnosticsList,
        style: &DiagnosticsListStyle,
        bounds: egui::Rect,
        scale: f32,
    ) -> Result<(), EguiDiagnosticsListError> {
        let snapshot = diagnostics.render_snapshot();
        let y = bounds.top();
        let available = snapshot
            .items
            .iter()
            .any(|item| snapshot.visible.visible_ids.contains(&item.id) && item.quickfix.is_some());
        let actions = if snapshot.state.bulk_preview_open {
            vec![
                (
                    "適用",
                    available.then_some(DiagnosticsListAction::ConfirmBulkApply),
                ),
                ("キャンセル", Some(DiagnosticsListAction::CancelBulkPreview)),
            ]
        } else {
            vec![(
                "一括修正のプレビュー",
                available.then_some(DiagnosticsListAction::OpenBulkPreview),
            )]
        };
        for (index, (label, action)) in actions.iter().enumerate() {
            let width = bounds.width() / actions.len() as f32;
            let rect = egui::Rect::from_min_size(
                egui::pos2(bounds.left() + width * index as f32, y),
                egui::vec2(width, style.scope_row_height),
            );
            self.control(
                ui,
                plan,
                output,
                diagnostics,
                style,
                scale,
                DiagnosticsControl {
                    bounds: rect,
                    kind: "bulk",
                    key: label,
                    label,
                    action: action.clone(),
                },
            )?;
        }
        Ok(())
    }
}
