//! Disclosure and quickfix interaction controls.
use super::super::accessibility::DiagnosticsAccessibility;
use super::super::identity::DiagnosticsTargetIdentity;
use super::super::types::{
    DiagnosticsListPaintPlan, EguiDiagnosticsListError, EguiDiagnosticsListOutput,
};
use super::EguiDiagnosticsListAdapter;
use crate::molecule::{DiagnosticsList, DiagnosticsListAction};

pub(super) struct DisclosureRenderContext<'a> {
    pub(super) plan: &'a mut DiagnosticsListPaintPlan,
    pub(super) output: &'a mut EguiDiagnosticsListOutput,
    pub(super) diagnostics: &'a mut DiagnosticsList,
    pub(super) item: &'a crate::molecule::DiagnosticItem,
    pub(super) expanded: bool,
    pub(super) bounds: egui::Rect,
    pub(super) response: egui::Response,
    pub(super) style: &'a super::super::types::DiagnosticsListStyle,
    pub(super) scale: f32,
}

impl EguiDiagnosticsListAdapter {
    pub(super) fn render_disclosure(
        &mut self,
        ui: &egui::Ui,
        context: DisclosureRenderContext<'_>,
    ) -> Result<bool, EguiDiagnosticsListError> {
        let DisclosureRenderContext {
            plan,
            output,
            diagnostics,
            item,
            expanded,
            bounds,
            response,
            style,
            scale,
        } = context;
        let label = if expanded {
            "折りたたむ"
        } else {
            "展開"
        };
        DiagnosticsAccessibility::publish_accessibility(
            ui,
            &response,
            bounds,
            label,
            egui::accesskit::Role::Button,
            DiagnosticsTargetIdentity::disclosure(item.id.as_str()),
            crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::DiagnosticsItem,
        );
        let clicked = DiagnosticsAccessibility::pointer_click_requested(ui, &response)
            || DiagnosticsAccessibility::accesskit_click_requested(ui, &response);
        if clicked {
            self.focused_scope = None;
            self.focused_item = Some(item.id.as_str().to_string());
            ui.memory_mut(|memory| memory.request_focus(self.id.with(item.id.as_str())));
            output.events.extend(
                diagnostics.apply_action(DiagnosticsListAction::ToggleFixPreview(item.id.clone())),
            );
        }
        self.paint_text(plan, bounds, if expanded { "-" } else { "+" }, style, scale)?;
        Ok(clicked)
    }

    pub(super) fn render_quickfix(
        &self,
        ui: &egui::Ui,
        output: &mut EguiDiagnosticsListOutput,
        diagnostics: &mut DiagnosticsList,
        item: &crate::molecule::DiagnosticItem,
        quickfix: &crate::molecule::DiagnosticAction,
        clipped_bounds: egui::Rect,
        viewport: egui::Rect,
    ) {
        let fix_bounds = egui::Rect::from_min_size(
            egui::pos2(
                clipped_bounds.right() - super::super::paint::DIAGNOSTICS_QUICKFIX_RIGHT_INSET,
                clipped_bounds.top() + super::super::paint::DIAGNOSTICS_DISCLOSURE_TOP_INSET,
            ),
            egui::vec2(
                super::super::paint::DIAGNOSTICS_QUICKFIX_WIDTH,
                (clipped_bounds.height()
                    - super::super::paint::DIAGNOSTICS_DISCLOSURE_HEIGHT_INSET)
                    .max(1.0),
            ),
        );
        let fix_bounds = fix_bounds.intersect(viewport);
        let response = ui.interact(
            fix_bounds,
            self.id.with((item.id.as_str(), "quickfix")),
            egui::Sense::click(),
        );
        DiagnosticsAccessibility::publish_accessibility(
            ui,
            &response,
            fix_bounds,
            &quickfix.label,
            egui::accesskit::Role::Button,
            DiagnosticsTargetIdentity::fix(item.id.as_str()),
            crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::DiagnosticsFix,
        );
        let keyboard_activation = (ui.is_enabled() && response.enabled() && response.has_focus())
            .then(|| {
                ui.input(|input| {
                    [egui::Key::Enter, egui::Key::Space]
                        .into_iter()
                        .find(|key| input.key_pressed(*key))
                })
            });
        if let Some(key) = keyboard_activation.flatten() {
            ui.input_mut(|input| {
                let modifiers = input.modifiers;
                input.consume_key(modifiers, key);
            });
        }
        if DiagnosticsAccessibility::pointer_click_requested(ui, &response)
            || DiagnosticsAccessibility::accesskit_click_requested(ui, &response)
            || keyboard_activation.flatten().is_some()
        {
            output
                .events
                .extend(diagnostics.apply_action(DiagnosticsListAction::ApplyFix(item.id.clone())));
        }
    }
}
