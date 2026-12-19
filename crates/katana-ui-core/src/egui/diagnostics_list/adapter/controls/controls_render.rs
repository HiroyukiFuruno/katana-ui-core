use super::{
    DiagnosticsAccessibility, DiagnosticsControl, DiagnosticsGroupBy, DiagnosticsList,
    DiagnosticsListAction, DiagnosticsListPaintPlan, DiagnosticsListRenderSnapshot,
    DiagnosticsListStyle, DiagnosticsTargetIdentity, EguiDiagnosticsListAdapter,
    EguiDiagnosticsListError, EguiDiagnosticsListOutput,
};

impl EguiDiagnosticsListAdapter {
    pub(in super::super) fn controls_height(
        snapshot: &DiagnosticsListRenderSnapshot,
        style: &DiagnosticsListStyle,
    ) -> f32 {
        let rows = if snapshot.options.group_by == DiagnosticsGroupBy::None {
            1
        } else {
            2
        };
        rows as f32 * style.scope_row_height
    }

    pub(in super::super) fn render_controls(
        &mut self,
        ui: &mut egui::Ui,
        plan: &mut DiagnosticsListPaintPlan,
        output: &mut EguiDiagnosticsListOutput,
        diagnostics: &mut DiagnosticsList,
        style: &DiagnosticsListStyle,
        bounds: egui::Rect,
        scale: f32,
    ) -> Result<(), EguiDiagnosticsListError> {
        let y = self.render_group_controls(ui, plan, output, diagnostics, style, bounds, scale)?;
        self.render_bulk_controls(
            ui,
            plan,
            output,
            diagnostics,
            style,
            egui::Rect::from_min_max(egui::pos2(bounds.left(), y), bounds.max),
            scale,
        )
    }

    pub(super) fn render_group_controls(
        &mut self,
        ui: &mut egui::Ui,
        plan: &mut DiagnosticsListPaintPlan,
        output: &mut EguiDiagnosticsListOutput,
        diagnostics: &mut DiagnosticsList,
        style: &DiagnosticsListStyle,
        bounds: egui::Rect,
        scale: f32,
    ) -> Result<f32, EguiDiagnosticsListError> {
        let snapshot = diagnostics.render_snapshot();
        let mut y = bounds.top();
        if snapshot.options.group_by != DiagnosticsGroupBy::None {
            for (index, label, action) in [
                (
                    0,
                    "すべて折りたたむ",
                    DiagnosticsListAction::CollapseVisibleGroups,
                ),
                (1, "すべて展開", DiagnosticsListAction::ExpandVisibleGroups),
            ] {
                let rect = egui::Rect::from_min_size(
                    egui::pos2(bounds.left() + bounds.width() * index as f32 / 2.0, y),
                    egui::vec2(bounds.width() / 2.0, style.scope_row_height),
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
                        kind: "groups",
                        key: label,
                        label,
                        action: Some(action),
                    },
                )?;
            }
            y += style.scope_row_height;
        }
        Ok(y)
    }

    pub(in super::super) fn control(
        &mut self,
        ui: &mut egui::Ui,
        plan: &mut DiagnosticsListPaintPlan,
        output: &mut EguiDiagnosticsListOutput,
        diagnostics: &mut DiagnosticsList,
        style: &DiagnosticsListStyle,
        scale: f32,
        control: DiagnosticsControl<'_>,
    ) -> Result<(), EguiDiagnosticsListError> {
        let DiagnosticsControl {
            bounds,
            kind,
            key,
            label,
            action,
        } = control;
        let identity = DiagnosticsTargetIdentity::control(kind, key);
        let response = ui.interact(
            bounds,
            self.id.with(&identity),
            if action.is_some() {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            },
        );
        DiagnosticsAccessibility::publish_accessibility_with_enabled(ui, response.id, bounds, label, egui::accesskit::Role::Button, identity, crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::DiagnosticsFix, action.is_some() && ui.is_enabled() && response.enabled());
        let keyboard = ui.is_enabled()
            && response.enabled()
            && response.has_focus()
            && ui.input_mut(|input| {
                input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                    || input.consume_key(egui::Modifiers::NONE, egui::Key::Space)
            });
        if (keyboard
            || DiagnosticsAccessibility::pointer_click_requested(ui, &response)
            || DiagnosticsAccessibility::accesskit_click_requested(ui, &response))
            && let Some(action) = action
        {
            output.events.extend(diagnostics.apply_action(action));
            ui.ctx().request_repaint();
        }
        self.paint_text(plan, bounds, label, style, scale)
    }
}
