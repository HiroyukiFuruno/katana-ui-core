use super::super::types::{EguiTextCommandSurfaceError, EguiTextCommandSurfaceOutput};
use super::ordered_history_input::OrderedHistoryInput;
use super::{EguiTextCommandSurfaceRoot, TextCommandSurfaceStyle};
use crate::egui::text_surface::OrderedKeyboardInput;

impl EguiTextCommandSurfaceRoot {
    pub(super) fn render_children(
        &mut self,
        ui: &mut egui::Ui,
        style: &TextCommandSurfaceStyle,
        enabled: bool,
        frame_serial: u64,
    ) -> Result<EguiTextCommandSurfaceOutput, EguiTextCommandSurfaceError> {
        let mut ordered_history_changed = false;
        let selection_root = std::sync::Arc::clone(&self.ordered_history_selection_root);
        let mut ordered_history =
            self.ordered_history
                .as_deref_mut()
                .map(|port| OrderedHistoryInput {
                    port,
                    deliveries: &mut self.ordered_history_deliveries,
                    frame: frame_serial,
                    selection_root: &selection_root,
                    selection_visible: self.ordered_history_selection_visible,
                    changed: &mut ordered_history_changed,
                });
        let output_result = ui
            .add_enabled_ui(enabled, |ui| {
                self.adapter.show_with_tab_strip(
                    ui,
                    &mut self.surface,
                    style,
                    self.tab_strip.as_mut(),
                    self.status_bar.as_mut(),
                    self.diagnostics_list.as_mut(),
                    self.editor_viewport.as_mut(),
                    ordered_history
                        .as_mut()
                        .map(|handler| handler as &mut dyn OrderedKeyboardInput),
                )
            })
            .inner;
        if ordered_history_changed {
            self.global_generation
                .set(self.global_generation.get().saturating_add(1));
            self.state_revision = self.state_revision.saturating_add(1);
        }
        output_result
    }
}

impl EguiTextCommandSurfaceRoot {
    pub(super) fn render_blocked_children(
        &mut self,
        ui: &mut egui::Ui,
        style: &TextCommandSurfaceStyle,
        blocked: bool,
        history_frame: u64,
    ) -> Result<EguiTextCommandSurfaceOutput, super::EguiTextCommandSurfaceRootError> {
        let modal_events = blocked.then(|| ui.input_mut(|input| std::mem::take(&mut input.events)));
        let output_result = self.render_children(ui, style, !blocked, history_frame);
        if let Some(events) = modal_events {
            ui.input_mut(|input| input.events = events);
        }
        let output = output_result?;
        let dialog = if let Some(dialog) = self.selection_dialog.as_mut() {
            dialog
                .show(ui.ctx(), style)
                .map_err(super::EguiTextCommandSurfaceRootError::Serialization)?
        } else {
            None
        };
        Ok(output.with_selection_dialog(dialog))
    }
}
