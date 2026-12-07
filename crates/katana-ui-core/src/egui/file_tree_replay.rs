use super::{EguiFileTreeAdapter, EguiFileTreeEvent, EguiFileTreeOptions, FileTreeSnapshot};
use crate::egui::context_menu::ContextMenuPresentationItem;

#[derive(Clone, Default)]
struct ReplaySlot {
    frame: u64,
    pass: usize,
    selections: Vec<(EguiFileTreeEvent, u64)>,
}

impl EguiFileTreeAdapter {
    pub(super) fn take_valid_replay_events(
        &self,
        ui: &egui::Ui,
        snapshot: &FileTreeSnapshot,
        options: &EguiFileTreeOptions,
    ) -> Vec<EguiFileTreeEvent> {
        let context = ui.ctx();
        let slot = self.replay_slot(context);
        let Some(replay) = context.data_mut(|data| data.remove_temp::<ReplaySlot>(slot)) else {
            return Vec::new();
        };
        if replay.frame != context.cumulative_frame_nr() {
            return Vec::new();
        }
        if replay.pass == context.current_pass_index() {
            context.data_mut(|data| data.insert_temp(slot, replay));
            return Vec::new();
        }
        if !ui.is_enabled() {
            return Vec::new();
        }
        replay
            .selections
            .into_iter()
            .filter_map(|(event, fingerprint)| {
                let EguiFileTreeEvent::ContextMenuSelected(selection) = &event;
                let (_, row) = snapshot.indexed_row(&selection.row_id)?;
                (super::row_projection_fingerprint(row) == fingerprint
                    && enabled_item(&options.context_menu_items, &selection.item_id))
                .then_some(event)
            })
            .collect()
    }

    pub(super) fn record_current_pass_events(
        &self,
        context: &egui::Context,
        events: &[EguiFileTreeEvent],
        snapshot: &FileTreeSnapshot,
    ) {
        if events.is_empty() {
            return;
        }
        let selections = events
            .iter()
            .filter_map(|event| {
                let EguiFileTreeEvent::ContextMenuSelected(selection) = event;
                let (_, row) = snapshot.indexed_row(&selection.row_id)?;
                Some((event.clone(), super::row_projection_fingerprint(row)))
            })
            .collect();
        /* WHY: egui が同じ入力を再描画するときだけ、先のパスで消費した選択を使う。 */
        let replay = ReplaySlot {
            frame: context.cumulative_frame_nr(),
            pass: context.current_pass_index(),
            selections,
        };
        let slot = self.replay_slot(context);
        context.data_mut(|data| data.insert_temp(slot, replay));
    }

    fn replay_slot(&self, context: &egui::Context) -> egui::Id {
        self.id.with("selection-replay").with(context.viewport_id())
    }
}

fn enabled_item(items: &[ContextMenuPresentationItem], item_id: &str) -> bool {
    items.iter().any(|item| {
        item.enabled
            && item.kind.is_selectable()
            && (item.id == item_id || enabled_item(&item.children, item_id))
    })
}
