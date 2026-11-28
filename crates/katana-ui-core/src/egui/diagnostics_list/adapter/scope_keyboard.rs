//! Retained scope focus reconciliation and horizontal navigation.
use super::super::identity::DiagnosticsTargetIdentity;
use super::super::types::EguiDiagnosticsListOutput;
use super::EguiDiagnosticsListAdapter;
use crate::molecule::{
    DiagnosticKeyboardInput, DiagnosticsList, DiagnosticsListAction, DiagnosticsListRenderSnapshot,
};

impl EguiDiagnosticsListAdapter {
    pub(super) fn clear_stale_focus(
        &mut self,
        ui: &egui::Ui,
        snapshot: &DiagnosticsListRenderSnapshot,
    ) {
        if self.focused_item.as_ref().is_some_and(|focused| {
            !snapshot
                .visible
                .visible_ids
                .iter()
                .any(|id| id.as_str() == focused)
        }) && let Some(focused) = self.focused_item.take()
        {
            ui.memory_mut(|memory| memory.surrender_focus(self.id.with(focused)));
        }
        let stale_focused_scope = self
            .focused_scope
            .as_deref()
            .filter(|focused_scope| {
                !snapshot
                    .scopes
                    .iter()
                    .any(|scope| scope.key.as_str() == *focused_scope)
            })
            .map(str::to_owned);
        if let Some(stale_focused_scope) = stale_focused_scope {
            self.focused_scope = None;
            ui.memory_mut(|memory| {
                memory.surrender_focus(
                    self.id
                        .with(DiagnosticsTargetIdentity::scope(&stale_focused_scope)),
                );
            });
        }
    }
    pub(super) fn scope_keyboard(
        ui: &egui::Ui,
        scope_has_focus: bool,
    ) -> Option<(DiagnosticKeyboardInput, egui::Key)> {
        scope_has_focus
            .then(|| {
                ui.input(|input| {
                    if input.key_pressed(egui::Key::ArrowRight) {
                        Some((DiagnosticKeyboardInput::ScopeNext, egui::Key::ArrowRight))
                    } else if input.key_pressed(egui::Key::ArrowLeft) {
                        Some((DiagnosticKeyboardInput::ScopePrevious, egui::Key::ArrowLeft))
                    } else {
                        None
                    }
                })
            })
            .flatten()
    }
    pub(super) fn apply_scope_keyboard(
        &mut self,
        ui: &egui::Ui,
        output: &mut EguiDiagnosticsListOutput,
        diagnostics: &mut DiagnosticsList,
        keyboard: DiagnosticKeyboardInput,
        key: egui::Key,
    ) {
        ui.input_mut(|input| {
            let modifiers = input.modifiers;
            input.consume_key(modifiers, key);
        });
        ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
        output
            .events
            .extend(diagnostics.apply_action(DiagnosticsListAction::Keyboard(keyboard)));
        diagnostics
            .render_snapshot()
            .state
            .selected_scope_key
            .iter()
            .for_each(|scope| {
                self.focused_item = None;
                self.focused_scope = Some(scope.as_str().to_owned());
                ui.memory_mut(|memory| {
                    memory.request_focus(
                        self.id
                            .with(DiagnosticsTargetIdentity::scope(scope.as_str())),
                    );
                });
            });
    }
}
