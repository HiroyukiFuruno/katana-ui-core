//! Scope and severity filter controls.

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

    fn render_scopes(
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
        let scope_row = egui::Rect::from_min_size(
            egui::pos2(header.left(), header.bottom() - style.scope_row_height),
            egui::vec2(header.width(), style.scope_row_height),
        );
        let scope_count = snapshot.scopes.len();
        for scope in &snapshot.scopes {
            let label_width = self.text_width(&scope.label, style, scale)?
                + super::super::paint::DIAGNOSTICS_SCOPE_LABEL_PADDING;
            let bounds = egui::Rect::from_min_size(
                egui::pos2(
                    x,
                    scope_row.top() + super::super::paint::DIAGNOSTICS_SMALL_INSET,
                ),
                egui::vec2(
                    label_width,
                    scope_row.height() - super::super::paint::DIAGNOSTICS_DOUBLE_INSET,
                ),
            );
            let response = self.scope_response(
                ui,
                bounds,
                scope.key.as_str(),
                &scope.accessible_label,
                scope_count > 1,
            );
            if scope_count > 1
                && (DiagnosticsAccessibility::pointer_click_requested(ui, &response)
                    || DiagnosticsAccessibility::accesskit_click_requested(ui, &response))
            {
                self.focused_item = None;
                self.focused_scope = Some(scope.key.as_str().to_string());
                response.request_focus();
                output.events.extend(
                    diagnostics.apply_action(DiagnosticsListAction::SelectScope(scope.key.clone())),
                );
            }
            self.paint_text(plan, bounds, &scope.label, style, scale)?;
            x += label_width + super::super::paint::DIAGNOSTICS_SMALL_INSET;
        }
        Ok(())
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
    fn scope_response(
        &self,
        ui: &mut egui::Ui,
        bounds: egui::Rect,
        key: &str,
        label: &str,
        enabled: bool,
    ) -> egui::Response {
        let identity = DiagnosticsTargetIdentity::scope(key);
        let response = ui.interact(
            bounds,
            self.id.with(identity.clone()),
            if enabled {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            },
        );
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                response.id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    ..egui::EventFilter::default()
                },
            );
        });
        DiagnosticsAccessibility::publish_accessibility_with_enabled(
                    ui,
                    response.id,
                    bounds,
                    label,
                    egui::accesskit::Role::RadioButton,
                    identity,
                    crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::DiagnosticsScope,
                    enabled && ui.is_enabled() && response.enabled(),
                );
        response
    }
}
