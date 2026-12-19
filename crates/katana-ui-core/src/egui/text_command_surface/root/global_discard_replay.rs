//! Single-callback replay coordinator for discarded global-shortcut passes.

use super::global_actions::KucGlobalActionEvent;

#[derive(Clone, Default)]
struct ReplaySlot {
    installed: bool,
    finalize_on_next_begin: bool,
    current_pass: Vec<KucGlobalActionEvent>,
    replay: Vec<KucGlobalActionEvent>,
}

/// Stores only the current pass in egui context data and installs one end-pass
/// callback per retained root and viewport.
pub(super) struct GlobalDiscardReplay {
    key: egui::Id,
}

impl GlobalDiscardReplay {
    pub(super) fn new(context: &egui::Context, root_identity: &str) -> Self {
        let viewport = context.viewport_id();
        let key = egui::Id::unique((
            "kuc-global-action-replay-after-discard",
            root_identity,
            viewport,
        ));
        let install = context.data_mut(|data| {
            let mut slot = data.get_temp::<ReplaySlot>(key).unwrap_or_default();
            if slot.installed {
                return false;
            }
            slot.installed = true;
            data.insert_temp(key, slot);
            true
        });
        if install {
            Self::install_callbacks(context, key, viewport);
        }
        Self { key }
    }

    fn install_callbacks(context: &egui::Context, key: egui::Id, viewport: egui::ViewportId) {
        context.on_begin_pass(
            "kuc global action replay after discard retry",
            std::sync::Arc::new(move |ui| Self::on_begin_pass(key, viewport, ui)),
        );
        context.on_end_pass(
            "kuc global action replay after discard",
            std::sync::Arc::new(move |ui| Self::on_end_pass(key, viewport, ui)),
        );
    }

    fn on_begin_pass(key: egui::Id, viewport: egui::ViewportId, ui: &mut egui::Ui) {
        if ui.ctx().viewport_id() != viewport {
            return;
        }
        let retry = ui.ctx().current_pass_index() > 0;
        ui.ctx().data_mut(|data| {
            let mut slot = data.remove_temp::<ReplaySlot>(key).unwrap_or_default();
            if slot.finalize_on_next_begin {
                if retry {
                    slot.replay.extend(std::mem::take(&mut slot.current_pass));
                } else {
                    slot.current_pass.clear();
                }
                slot.finalize_on_next_begin = false;
            }
            data.insert_temp(key, slot);
        });
    }

    fn on_end_pass(key: egui::Id, viewport: egui::ViewportId, ui: &mut egui::Ui) {
        if ui.ctx().viewport_id() != viewport {
            return;
        }
        let discard = ui.ctx().will_discard();
        ui.ctx().data_mut(|data| {
            let mut slot = data.remove_temp::<ReplaySlot>(key).unwrap_or_default();
            if discard {
                slot.replay.extend(std::mem::take(&mut slot.current_pass));
            } else {
                /* WHY: 後続callbackがこのcallbackの後でdiscardを要求できるため、retry開始まで確定しない。 */
                slot.finalize_on_next_begin = true;
            }
            data.insert_temp(key, slot);
        });
    }

    /// Takes events replayed from the immediately preceding discarded pass.
    pub(super) fn take_replay(&self, context: &egui::Context) -> Vec<KucGlobalActionEvent> {
        context.data_mut(|data| {
            let mut slot = data.remove_temp::<ReplaySlot>(self.key).unwrap_or_default();
            let replay = std::mem::take(&mut slot.replay);
            data.insert_temp(self.key, slot);
            replay
        })
    }

    /// Replaces, rather than appends, this pass's consumed global events.
    pub(super) fn record_current_pass(
        &self,
        context: &egui::Context,
        events: Vec<KucGlobalActionEvent>,
    ) {
        context.data_mut(|data| {
            let mut slot = data.remove_temp::<ReplaySlot>(self.key).unwrap_or_default();
            slot.current_pass = events;
            slot.finalize_on_next_begin = false;
            data.insert_temp(self.key, slot);
        });
    }
}

#[cfg(test)]
#[path = "global_discard_replay/tests.rs"]
mod tests;
