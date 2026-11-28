//! Row focus and activation, independent of child control actions.
use super::super::accessibility::DiagnosticsAccessibility;
use super::super::identity::DiagnosticsTargetIdentity;
use super::super::paint::DiagnosticsPaint;
use super::super::types::EguiDiagnosticsListError;
use super::EguiDiagnosticsListAdapter;
use super::items::DiagnosticRow;
use crate::molecule::DiagnosticsListAction;

impl EguiDiagnosticsListAdapter {
    pub(super) fn render_row(
        &mut self,
        ui: &mut egui::Ui,
        row: &mut DiagnosticRow<'_>,
    ) -> Result<(), EguiDiagnosticsListError> {
        let bounds = row.bounds.intersect(row.layout.viewport);
        if row.selected {
            row.plan.operations.push(DiagnosticsPaint::fill(
                DiagnosticsPaint::ui_rect(row.layout.viewport),
                DiagnosticsPaint::ui_rect(bounds),
                row.layout.style.selected,
            ));
        }
        let response = self.row_response(ui, row);
        let disclosure = self.row_disclosure(ui, row)?;
        let supplemental = self.row_supplemental(ui, row)?;
        let pointer_click = DiagnosticsAccessibility::pointer_click_requested(ui, &response);
        let quickfix_pointer = row.item.quickfix.is_some()
            && pointer_click
            && ui.input(|input| {
                input.pointer.interact_pos().is_some_and(|point| {
                    point.x
                        >= bounds.right() - super::super::paint::DIAGNOSTICS_QUICKFIX_RIGHT_INSET
                })
            });
        let clicked =
            pointer_click || DiagnosticsAccessibility::accesskit_click_requested(ui, &response);
        if clicked && !disclosure && !supplemental && !quickfix_pointer {
            self.focused_scope = None;
            self.focused_item = Some(row.item.id.as_str().to_owned());
            response.request_focus();
            row.output.events.extend(
                row.diagnostics
                    .apply_action(DiagnosticsListAction::Activate(row.item.id.clone())),
            );
        }
        self.paint_row(row)?;
        if let Some(quickfix) = &row.item.quickfix {
            self.render_quickfix(
                ui,
                row.output,
                row.diagnostics,
                row.item,
                quickfix,
                bounds,
                row.layout.viewport,
            );
        }
        Ok(())
    }

    fn row_response(&self, ui: &mut egui::Ui, row: &DiagnosticRow<'_>) -> egui::Response {
        let response = ui.interact(
            row.bounds.intersect(row.layout.viewport),
            self.id.with(row.item.id.as_str()),
            egui::Sense::click(),
        );
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                response.id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    escape: true,
                    ..egui::EventFilter::default()
                },
            )
        });
        DiagnosticsAccessibility::publish_accessibility(ui, &response, row.bounds,
            &format!("{:?}: {}", row.item.severity, row.item.message), egui::accesskit::Role::ListItem,
            DiagnosticsTargetIdentity::item(row.item.id.as_str()),
            crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::DiagnosticsItem);
        response
    }
}
