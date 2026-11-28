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
mod tests {
    use super::*;
    use crate::egui::text_command_surface::KucGlobalActionTarget;

    fn event(label: &[u8]) -> KucGlobalActionEvent {
        KucGlobalActionEvent {
            target: KucGlobalActionTarget::from_opaque_bytes(label),
        }
    }

    #[test]
    fn second_discard_never_replays_a_prior_confirmed_shortcut() {
        let context = egui::Context::default();
        let replay = GlobalDiscardReplay::new(&context, "discard-replay-test-root");
        let first = event(b"first");
        let mut first_passes = Vec::new();
        let mut pass = 0;
        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            first_passes.push(replay.take_replay(ui.ctx()));
            replay.record_current_pass(
                ui.ctx(),
                if pass == 0 {
                    vec![first.clone()]
                } else {
                    Vec::new()
                },
            );
            if pass == 0 {
                ui.ctx().request_discard("first shortcut pass");
            }
            pass += 1;
        });
        output.textures_delta.clear();
        assert_eq!(first_passes, vec![Vec::new(), vec![first]]);

        let mut second_passes = Vec::new();
        let mut second_pass = 0;
        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            second_passes.push(replay.take_replay(ui.ctx()));
            replay.record_current_pass(ui.ctx(), Vec::new());
            if second_pass == 0 {
                ui.ctx().request_discard("unrelated later pass");
            }
            second_pass += 1;
        });
        output.textures_delta.clear();
        assert_eq!(second_passes, vec![Vec::new(), Vec::new()]);
    }

    #[test]
    fn late_end_pass_discard_replays_shortcut_once_on_retry() {
        let context = egui::Context::default();
        let replay = GlobalDiscardReplay::new(&context, "late-discard-replay-root");
        let shortcut = event(b"late");
        let late_discard = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        let mut observed = Vec::new();

        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            observed.push(replay.take_replay(ui.ctx()));
            replay.record_current_pass(ui.ctx(), vec![shortcut.clone()]);
            let late_discard = std::sync::Arc::clone(&late_discard);
            ui.ctx().on_end_pass(
                "test late global shortcut discard",
                std::sync::Arc::new(move |ui| {
                    if late_discard.swap(false, std::sync::atomic::Ordering::AcqRel) {
                        ui.ctx().request_discard("late global shortcut discard");
                    }
                }),
            );
        });
        output.textures_delta.clear();

        assert_eq!(observed, vec![Vec::new(), vec![shortcut]]);
    }

    #[test]
    fn foreign_viewport_does_not_consume_root_discard_replay() {
        let context = egui::Context::default();
        let replay = GlobalDiscardReplay::new(&context, "foreign-viewport-replay-root");
        let event = event(b"root");
        replay.record_current_pass(&context, vec![event.clone()]);

        let mut output = context.run_ui(secondary_viewport_input(), |ui| {
            ui.ctx()
                .request_discard("foreign viewport must not consume root replay");
        });
        output.textures_delta.clear();
        assert!(replay.take_replay(&context).is_empty());

        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            ui.ctx()
                .request_discard("root viewport replays its own pass");
        });
        output.textures_delta.clear();
        assert_eq!(vec![event], replay.take_replay(&context));
    }

    fn secondary_viewport_input() -> egui::RawInput {
        let viewport = egui::ViewportId::from_hash_of("global-discard-replay-secondary");
        let mut input = egui::RawInput {
            viewport_id: viewport,
            ..egui::RawInput::default()
        };
        input
            .viewports
            .insert(viewport, egui::ViewportInfo::default());
        input
    }
}
