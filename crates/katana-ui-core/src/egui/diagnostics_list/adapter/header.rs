//! Scope and severity filter controls.

mod scopes;

use super::super::accessibility::DiagnosticsAccessibility;
use super::super::identity::DiagnosticsTargetIdentity;
use super::super::types::{
    DiagnosticsListPaintPlan, DiagnosticsListStyle, EguiDiagnosticsListError,
    EguiDiagnosticsListOutput,
};
use super::EguiDiagnosticsListAdapter;
use crate::molecule::{DiagnosticSeverity, DiagnosticsList, DiagnosticsListAction};

impl EguiDiagnosticsListAdapter {
    pub(super) fn render_scopes_and_severity(
        &mut self,
        ui: &mut egui::Ui,
        plan: &mut DiagnosticsListPaintPlan,
        output: &mut EguiDiagnosticsListOutput,
        diagnostics: &mut DiagnosticsList,
        style: &DiagnosticsListStyle,
        header: egui::Rect,
        scale: f32,
    ) -> Result<(), EguiDiagnosticsListError> {
        self.render_scopes(ui, plan, output, diagnostics, style, header, scale)?;
        self.render_severity_filters(ui, plan, output, diagnostics, style, header, scale)
    }

    fn render_severity_filters(
        &mut self,
        ui: &mut egui::Ui,
        plan: &mut DiagnosticsListPaintPlan,
        output: &mut EguiDiagnosticsListOutput,
        diagnostics: &mut DiagnosticsList,
        style: &DiagnosticsListStyle,
        header: egui::Rect,
        scale: f32,
    ) -> Result<(), EguiDiagnosticsListError> {
        let snapshot = diagnostics.render_snapshot();
        let mut x = header.left() + super::super::paint::DIAGNOSTICS_LEFT_INSET;
        for severity in DiagnosticSeverity::all() {
            let label = format!("{severity:?}");
            let width = self.text_width(&label, style, scale)?
                + super::super::paint::DIAGNOSTICS_FILTER_PADDING;
            let bounds = egui::Rect::from_min_size(
                egui::pos2(
                    x,
                    header.top() + super::super::paint::DIAGNOSTICS_SMALL_INSET,
                ),
                egui::vec2(
                    width,
                    style.header_height - super::super::paint::DIAGNOSTICS_DOUBLE_INSET,
                ),
            );
            let response = ui.interact(
                bounds,
                self.id.with(format!("filter-{severity:?}")),
                egui::Sense::click(),
            );
            DiagnosticsAccessibility::publish_accessibility(
                ui,
                &response,
                bounds,
                &label,
                egui::accesskit::Role::CheckBox,
                DiagnosticsTargetIdentity::severity_filter(severity),
                crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::DiagnosticsSeverityFilter,
            );
            if DiagnosticsAccessibility::pointer_click_requested(ui, &response)
                || DiagnosticsAccessibility::accesskit_click_requested(ui, &response)
            {
                let mut filters = snapshot.options.severity_filter.clone();
                if !filters.remove(&severity) {
                    filters.insert(severity);
                }
                output.events.extend(
                    diagnostics.apply_action(DiagnosticsListAction::SetSeverityFilter(filters)),
                );
            }
            self.paint_text(plan, bounds, &label, style, scale)?;
            x += width + super::super::paint::DIAGNOSTICS_SMALL_INSET;
        }
        Ok(())
    }
}
