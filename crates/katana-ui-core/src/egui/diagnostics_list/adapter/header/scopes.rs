use super::super::super::paint::{self, DiagnosticsPaint};
use super::{
    DiagnosticsAccessibility, DiagnosticsList, DiagnosticsListAction, DiagnosticsListPaintPlan,
    DiagnosticsListStyle, DiagnosticsTargetIdentity, EguiDiagnosticsListAdapter,
    EguiDiagnosticsListError, EguiDiagnosticsListOutput,
};
impl EguiDiagnosticsListAdapter {
    pub(super) fn render_scopes(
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
        let mut x = header.left() + paint::DIAGNOSTICS_LEFT_INSET;
        let scope_row = egui::Rect::from_min_size(
            egui::pos2(header.left(), header.bottom() - style.scope_row_height),
            egui::vec2(header.width(), style.scope_row_height),
        );
        let mut controls = Vec::with_capacity(snapshot.scopes.len());
        for scope in &snapshot.scopes {
            let bounds = self.scope_bounds(x, scope_row, &scope.label, style, scale)?;
            let response = self.scope_response(
                ui,
                bounds,
                scope.key.as_str(),
                &scope.accessible_label,
                snapshot.scopes.len() > 1,
            );
            if snapshot.scopes.len() > 1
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
            controls.push((scope, bounds, response.id));
            x = bounds.right() + paint::DIAGNOSTICS_SMALL_INSET;
        }
        /* WHY: 後続のボタンで選択が変わっても、同じフレームで選択済みになるのは一つだけ。 */
        let current = diagnostics.selected_scope();
        for (scope, bounds, id) in controls {
            let selected = current == Some(&scope.key);
            ui.ctx().accesskit_node_builder(id, |node| {
                node.set_selected(selected);
                node.set_toggled(egui::accesskit::Toggled::from(selected));
            });
            if selected {
                plan.operations.push(DiagnosticsPaint::fill(
                    DiagnosticsPaint::ui_rect(scope_row),
                    DiagnosticsPaint::ui_rect(bounds),
                    style.selected,
                ));
            }
            self.paint_text(plan, bounds, &scope.label, style, scale)?;
        }
        Ok(())
    }

    fn scope_bounds(
        &mut self,
        x: f32,
        scope_row: egui::Rect,
        label: &str,
        style: &DiagnosticsListStyle,
        scale: f32,
    ) -> Result<egui::Rect, EguiDiagnosticsListError> {
        let label_width =
            self.text_width(label, style, scale)? + paint::DIAGNOSTICS_SCOPE_LABEL_PADDING;
        Ok(egui::Rect::from_min_size(
            egui::pos2(x, scope_row.top() + paint::DIAGNOSTICS_SMALL_INSET),
            egui::vec2(
                label_width,
                scope_row.height() - paint::DIAGNOSTICS_DOUBLE_INSET,
            ),
        ))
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
