use std::sync::{
    Arc, Weak,
    atomic::{AtomicU8, Ordering},
};

const PENDING: u8 = 0;
const COMMITTED: u8 = 1;
const DISCARDED: u8 = 2;

#[derive(Debug, Clone)]
pub(super) struct TabStripPassCommit(Arc<AtomicU8>);

#[derive(Default)]
struct PendingPass {
    pending: Vec<Weak<AtomicU8>>,
    recent: Vec<Weak<AtomicU8>>,
}

impl TabStripPassCommit {
    pub(super) fn committed() -> Self {
        Self(Arc::new(AtomicU8::new(COMMITTED)))
    }

    pub(super) fn is_committed(&self) -> bool {
        self.0.load(Ordering::Acquire) == COMMITTED
    }

    pub(super) fn is_discarded(&self) -> bool {
        self.0.load(Ordering::Acquire) == DISCARDED
    }

    pub(super) fn watch(&self, context: &egui::Context) {
        self.0.store(PENDING, Ordering::Release);
        let viewport = context.viewport_id();
        let key = egui::Id::unique(("kuc.tab-strip-pass-commit", viewport));
        let (passes, install) = context.data_mut(|data| {
            if let Some(passes) = data.get_temp::<Arc<egui::mutex::Mutex<PendingPass>>>(key) {
                (passes, false)
            } else {
                let passes = Arc::new(egui::mutex::Mutex::new(PendingPass::default()));
                data.insert_temp(key, Arc::clone(&passes));
                (passes, true)
            }
        });
        passes.lock().pending.push(Arc::downgrade(&self.0));
        if install {
            Self::install_callbacks(context, passes, viewport);
        }
    }

    fn install_callbacks(
        context: &egui::Context,
        passes: Arc<egui::mutex::Mutex<PendingPass>>,
        viewport: egui::ViewportId,
    ) {
        let begin = Arc::clone(&passes);
        context.on_begin_pass(
            "kuc tab strip discard",
            Arc::new(move |ui| Self::on_begin_pass(&begin, viewport, ui)),
        );
        context.on_end_pass(
            "kuc tab strip commit",
            Arc::new(move |ui| Self::on_end_pass(&passes, viewport, ui)),
        );
    }

    fn on_begin_pass(
        passes: &egui::mutex::Mutex<PendingPass>,
        viewport: egui::ViewportId,
        ui: &mut egui::Ui,
    ) {
        if ui.ctx().viewport_id() != viewport {
            return;
        }
        let mut passes = passes.lock();
        if ui.ctx().current_pass_index() > 0 {
            for observation in passes.recent.drain(..).filter_map(|value| value.upgrade()) {
                observation.store(DISCARDED, Ordering::Release);
            }
        } else {
            passes.recent.clear();
        }
    }

    fn on_end_pass(
        passes: &egui::mutex::Mutex<PendingPass>,
        viewport: egui::ViewportId,
        ui: &mut egui::Ui,
    ) {
        if ui.ctx().viewport_id() != viewport {
            return;
        }
        let status = if ui.ctx().will_discard() {
            DISCARDED
        } else {
            COMMITTED
        };
        let mut passes = passes.lock();
        let pending = std::mem::take(&mut passes.pending);
        for observation in pending.iter().filter_map(Weak::upgrade) {
            observation.store(status, Ordering::Release);
        }
        passes.recent = pending;
    }
}

#[cfg(test)]
#[path = "pass_commit_tests.rs"]
mod tests;
