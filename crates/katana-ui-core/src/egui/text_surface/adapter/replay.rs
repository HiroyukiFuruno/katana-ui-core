use super::super::model::EguiTextSurfaceAdapter;

#[derive(Clone, Default)]
struct ReplaySlot {
    installed: bool,
    finalize_on_next_begin: bool,
    current_pass: Vec<crate::text_surface::TextSurfaceEvent>,
    replay: Vec<crate::text_surface::TextSurfaceEvent>,
}

impl EguiTextSurfaceAdapter {
    pub(super) fn take_discard_replay_events(
        &self,
        context: &egui::Context,
        surface_id: egui::Id,
    ) -> Vec<crate::text_surface::TextSurfaceEvent> {
        let slot = self.ensure_replay_slot(context, surface_id);
        context.data_mut(|data| {
            let mut replay = data.remove_temp::<ReplaySlot>(slot).unwrap_or_default();
            let events = std::mem::take(&mut replay.replay);
            data.insert_temp(slot, replay);
            events
        })
    }

    pub(super) fn record_current_pass_events(
        &self,
        context: &egui::Context,
        surface_id: egui::Id,
        events: Vec<crate::text_surface::TextSurfaceEvent>,
    ) {
        let slot = self.ensure_replay_slot(context, surface_id);
        context.data_mut(|data| {
            let mut replay = data.remove_temp::<ReplaySlot>(slot).unwrap_or_default();
            replay.current_pass = events;
            replay.finalize_on_next_begin = false;
            data.insert_temp(slot, replay);
        });
    }

    fn ensure_replay_slot(&self, context: &egui::Context, surface_id: egui::Id) -> egui::Id {
        let viewport = context.viewport_id();
        let slot = self.replay_slot.with((viewport, surface_id));
        let install = context.data_mut(|data| {
            let mut replay = data.get_temp::<ReplaySlot>(slot).unwrap_or_default();
            if replay.installed {
                return false;
            }
            replay.installed = true;
            data.insert_temp(slot, replay);
            true
        });
        if install {
            self.register_discard_replay_retry_callback(context, slot, viewport);
            self.register_discard_replay_callback(context, slot, viewport);
        }
        slot
    }

    fn register_discard_replay_retry_callback(
        &self,
        context: &egui::Context,
        slot: egui::Id,
        viewport: egui::ViewportId,
    ) {
        context.on_begin_pass(
            "kuc text input replay after discard retry",
            std::sync::Arc::new(move |ui| {
                if ui.ctx().viewport_id() != viewport {
                    return;
                }
                let retry = ui.ctx().current_pass_index() > 0;
                ui.ctx().data_mut(|data| {
                    let mut replay = data.remove_temp::<ReplaySlot>(slot).unwrap_or_default();
                    if replay.finalize_on_next_begin {
                        if retry {
                            replay
                                .replay
                                .extend(std::mem::take(&mut replay.current_pass));
                        } else {
                            replay.current_pass.clear();
                        }
                        replay.finalize_on_next_begin = false;
                    }
                    data.insert_temp(slot, replay);
                });
            }),
        );
    }

    fn register_discard_replay_callback(
        &self,
        context: &egui::Context,
        slot: egui::Id,
        viewport: egui::ViewportId,
    ) {
        context.on_end_pass(
            "kuc text input replay after discard",
            std::sync::Arc::new(move |ui| {
                if ui.ctx().viewport_id() != viewport {
                    return;
                }
                let discarded = ui.ctx().will_discard();
                ui.ctx().data_mut(|data| {
                    let mut replay = data.remove_temp::<ReplaySlot>(slot).unwrap_or_default();
                    if discarded {
                        replay
                            .replay
                            .extend(std::mem::take(&mut replay.current_pass));
                    } else {
                        /* WHY: 後続callbackがこのcallbackの後でdiscardを要求できるため、retry開始まで確定しない。 */
                        replay.finalize_on_next_begin = true;
                    }
                    data.insert_temp(slot, replay);
                });
            }),
        );
    }
}
