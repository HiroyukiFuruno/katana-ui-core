//! List keyboard actions and scrolling the selected row into view.
use super::super::types::EguiDiagnosticsListOutput;
use super::EguiDiagnosticsListAdapter;
use super::input::DiagnosticsKeyboardLayout;
use crate::molecule::{
    DiagnosticKeyboardInput, DiagnosticsList, DiagnosticsListAction, DiagnosticsListRenderSnapshot,
};
impl EguiDiagnosticsListAdapter {
    pub(super) fn list_keyboard(
        ui: &egui::Ui,
        is_diagnostics_focused: bool,
    ) -> Option<(DiagnosticKeyboardInput, egui::Key)> {
        ui.input(|input| {
            let list_keyboard = is_diagnostics_focused
                .then(|| {
                    [
                        (egui::Key::ArrowUp, DiagnosticKeyboardInput::ArrowUp),
                        (egui::Key::ArrowDown, DiagnosticKeyboardInput::ArrowDown),
                        (egui::Key::ArrowLeft, DiagnosticKeyboardInput::ArrowLeft),
                        (egui::Key::ArrowRight, DiagnosticKeyboardInput::ArrowRight),
                        (egui::Key::Enter, DiagnosticKeyboardInput::Enter),
                        (egui::Key::Space, DiagnosticKeyboardInput::Space),
                    ]
                    .into_iter()
                    .find_map(|(key, action)| input.key_pressed(key).then_some((action, key)))
                })
                .flatten();
            list_keyboard.or_else(|| {
                input.key_pressed(egui::Key::F8).then_some((
                    if input.modifiers.shift {
                        DiagnosticKeyboardInput::ShiftF8
                    } else {
                        DiagnosticKeyboardInput::F8
                    },
                    egui::Key::F8,
                ))
            })
        })
    }
    pub(super) fn apply_item_keyboard(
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
        if matches!(
            keyboard,
            DiagnosticKeyboardInput::ArrowUp
                | DiagnosticKeyboardInput::ArrowDown
                | DiagnosticKeyboardInput::ArrowLeft
                | DiagnosticKeyboardInput::ArrowRight
        ) {
            ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
        }
        let disclosure_action = self.focused_item.as_deref().and_then(|id| {
            let item_id = crate::molecule::DiagnosticId::new(id);
            let expanded = diagnostics
                .render_snapshot()
                .state
                .expanded_ids
                .contains(&item_id);
            match keyboard {
                DiagnosticKeyboardInput::ArrowRight if !expanded => Some(item_id),
                DiagnosticKeyboardInput::ArrowLeft if expanded => Some(item_id),
                _ => None,
            }
        });
        if let Some(id) = disclosure_action {
            output
                .events
                .extend(diagnostics.apply_action(DiagnosticsListAction::ToggleFixPreview(id)));
        } else {
            output
                .events
                .extend(diagnostics.apply_action(DiagnosticsListAction::Keyboard(keyboard)));
        }
    }
    pub(super) fn focus_selected_item(
        &mut self,
        ui: &egui::Ui,
        diagnostics: &DiagnosticsList,
        snapshot: &DiagnosticsListRenderSnapshot,
        layout: DiagnosticsKeyboardLayout<'_>,
    ) {
        let selected_id = diagnostics.render_snapshot().state.selected_id;
        if let Some(selected_id) = selected_id.as_ref() {
            self.focused_scope = None;
            self.focused_item = Some(selected_id.as_str().to_owned());
            ui.memory_mut(|memory| {
                memory.request_focus(self.id.with(selected_id.as_str()));
            });
        }
        if let Some(selected_id) = selected_id
            && let Some(index) = snapshot
                .visible
                .visible_ids
                .iter()
                .position(|id| id == &selected_id)
        {
            let selected_top = Self::item_top(
                snapshot,
                layout.heights,
                &selected_id,
                super::super::types::DiagnosticsListStyle::standard().scope_row_height,
            );
            let selected_bottom = selected_top
                + layout
                    .heights
                    .get(index)
                    .copied()
                    .unwrap_or(super::super::paint::DIAGNOSTICS_DEFAULT_ROW_HEIGHT);
            if selected_top < self.scroll_y {
                self.scroll_y = selected_top;
            } else if selected_bottom > self.scroll_y + layout.viewport.height() {
                self.scroll_y =
                    (selected_bottom - layout.viewport.height()).min(layout.max_scroll_y);
            }
        }
    }
}
