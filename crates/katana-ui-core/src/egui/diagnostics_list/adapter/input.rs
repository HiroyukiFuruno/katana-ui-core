//! Keyboard dispatch and one-shot closure handling for diagnostics.
use super::super::accessibility::DiagnosticsAccessibility;
use super::super::types::EguiDiagnosticsListOutput;
use super::EguiDiagnosticsListAdapter;
use crate::molecule::{DiagnosticsList, DiagnosticsListAction};

#[derive(Clone, Copy)]
pub(super) struct DiagnosticsKeyboardLayout<'a> {
    pub heights: &'a [f32],
    pub viewport: egui::Rect,
    pub max_scroll_y: f32,
}

impl EguiDiagnosticsListAdapter {
    pub(super) fn process_keyboard(
        &mut self,
        ui: &egui::Ui,
        output: &mut EguiDiagnosticsListOutput,
        row_heights: &[f32],
        viewport: egui::Rect,
        max_scroll_y: f32,
        diagnostics: &mut DiagnosticsList,
    ) {
        let snapshot = diagnostics.render_snapshot();
        if snapshot.state.bulk_preview_open {
            return;
        }
        self.clear_stale_focus(ui, &snapshot);
        let focused = ui.memory(|memory| memory.focused());
        let item_has_focus = self
            .focused_item
            .as_deref()
            .is_some_and(|id| focused == Some(self.id.with(id)));
        let scope_has_focus = self.focused_scope.as_deref().is_some_and(|scope| {
            focused
                == Some(
                    self.id
                        .with(super::super::identity::DiagnosticsTargetIdentity::scope(
                            scope,
                        )),
                )
        });
        let scope_keyboard = Self::scope_keyboard(ui, scope_has_focus);
        if let Some((keyboard, key)) = scope_keyboard {
            self.apply_scope_keyboard(ui, output, diagnostics, keyboard, key);
        }
        if let Some((keyboard, key)) = Self::list_keyboard(ui, item_has_focus || scope_has_focus)
            .filter(|_| scope_keyboard.is_none())
        {
            self.apply_item_keyboard(ui, output, diagnostics, keyboard, key);
            self.focus_selected_item(
                ui,
                diagnostics,
                &snapshot,
                DiagnosticsKeyboardLayout {
                    heights: row_heights,
                    viewport,
                    max_scroll_y,
                },
            );
        }
    }

    pub(super) fn process_focus_closure(
        &mut self,
        ui: &egui::Ui,
        output: &mut EguiDiagnosticsListOutput,
        surface: egui::Rect,
        diagnostics: &mut DiagnosticsList,
    ) {
        let snapshot = diagnostics.render_snapshot();
        let item_has_focus = self
            .focused_item
            .as_deref()
            .is_some_and(|id| ui.memory(|memory| memory.focused()) == Some(self.id.with(id)));
        let close_requested =
            item_has_focus && ui.input(|input| input.key_pressed(egui::Key::Escape));
        let outside_requested = DiagnosticsAccessibility::pointer_pressed_outside(ui, surface);
        if (close_requested || outside_requested)
            && let Some(id) = self.focused_item.take()
            && snapshot
                .state
                .expanded_ids
                .contains(&crate::molecule::DiagnosticId::new(id.clone()))
        {
            output.events.extend(diagnostics.apply_action(
                DiagnosticsListAction::ToggleFixPreview(crate::molecule::DiagnosticId::new(id)),
            ));
        }
    }
}

#[cfg(test)]
#[path = "input_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "input_focus_tests.rs"]
mod focus_tests;
