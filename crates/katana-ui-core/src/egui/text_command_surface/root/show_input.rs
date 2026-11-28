use super::global_actions::KucGlobalActionEvent;
use super::{
    EguiTextCommandSurfaceRoot, EguiTextCommandSurfaceRootError, global_action_render, modal_input,
};

impl EguiTextCommandSurfaceRoot {
    pub(super) fn begin_root_frame(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<(bool, u64), EguiTextCommandSurfaceRootError> {
        ui.ctx().enable_accesskit();
        let ordered_history_frame = ui.ctx().cumulative_frame_nr();
        self.ordered_history_deliveries
            .retain(|delivery| delivery.frame() == ordered_history_frame);
        self.frame_serial = self.frame_serial.saturating_add(1);
        self.global_generation
            .set(self.global_generation.get().saturating_add(1));
        if let Some(dialog) = self.selection_dialog.as_mut() {
            dialog.prepare_input(ui);
        }
        let dialog_open = self
            .selection_dialog
            .as_ref()
            .is_some_and(|dialog| dialog.is_open());
        if dialog_open {
            if let Some(dialog) = self.selection_dialog.as_mut() {
                dialog.capture_restore_focus(ui.ctx());
            }
            modal_input::suspend(self)?;
        }
        Ok((dialog_open, ordered_history_frame))
    }

    pub(super) fn collect_global_input(
        &mut self,
        ui: &mut egui::Ui,
        global_events: &mut Vec<KucGlobalActionEvent>,
        has_global_menu: bool,
    ) -> bool {
        let was_composing = self.global_ime_composing;
        ui.input(|input| {
            for event in &input.events {
                match event {
                    egui::Event::Ime(egui::ImeEvent::Preedit { text, .. }) => {
                        self.global_ime_composing = !text.is_empty()
                    }
                    egui::Event::Ime(egui::ImeEvent::Commit(_))
                    | egui::Event::WindowFocused(false) => self.global_ime_composing = false,
                    _ => {}
                }
            }
        });
        let global_menu_open = self
            .global_renderer
            .as_ref()
            .is_some_and(global_action_render::KucGlobalActionsRenderer::is_open)
            && has_global_menu;
        if !has_global_menu {
            self.global_renderer = None;
        }
        global_events.extend(
            self.global_actions
                .as_ref()
                .filter(|_| ui.is_enabled())
                .map_or_else(Vec::new, |actions| {
                    actions.consume_shortcut(
                        ui,
                        was_composing
                            || self.global_ime_composing
                            || self.surface.text.state().text_area.composition.is_some(),
                        self.global_document_focus,
                    )
                }),
        );
        global_menu_open
    }
}
