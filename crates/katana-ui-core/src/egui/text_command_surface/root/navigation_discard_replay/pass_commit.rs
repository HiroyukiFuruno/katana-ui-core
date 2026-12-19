use super::{
    Arc, AtomicU8, COMMITTED, DISCARDED, Observation, Ordering, PENDING, PassCommit, PendingPasses,
};

impl PassCommit {
    pub(super) fn pending(context: &egui::Context) -> Self {
        let commit = Self(Arc::new(AtomicU8::new(PENDING)));
        let (passes, install) = Self::passes(context);
        Self::watch(&passes, context, &commit);
        if install {
            Self::install_callbacks(context, passes);
        }
        commit
    }

    pub(super) fn passes(
        context: &egui::Context,
    ) -> (Arc<egui::mutex::Mutex<PendingPasses>>, bool) {
        let key = egui::Id::unique("kuc.navigation-discard-replay.commit");
        context.data_mut(|data| {
            if let Some(passes) = data.get_temp::<Arc<egui::mutex::Mutex<PendingPasses>>>(key) {
                (passes, false)
            } else {
                let passes = Arc::new(egui::mutex::Mutex::new(PendingPasses::default()));
                data.insert_temp(key, Arc::clone(&passes));
                (passes, true)
            }
        })
    }

    pub(super) fn watch(
        passes: &Arc<egui::mutex::Mutex<PendingPasses>>,
        context: &egui::Context,
        commit: &Self,
    ) {
        passes.lock().pending.push(Observation {
            viewport: context.viewport_id(),
            status: Arc::downgrade(&commit.0),
        });
    }

    pub(super) fn install_callbacks(
        context: &egui::Context,
        passes: Arc<egui::mutex::Mutex<PendingPasses>>,
    ) {
        let begin = Arc::clone(&passes);
        context.on_begin_pass(
            "kuc navigation discard replay retry",
            Arc::new(move |ui| Self::on_begin_pass(&begin, ui)),
        );
        context.on_end_pass(
            "kuc navigation discard replay commit",
            Arc::new(move |ui| Self::on_end_pass(&passes, ui)),
        );
    }

    pub(super) fn on_begin_pass(passes: &egui::mutex::Mutex<PendingPasses>, ui: &mut egui::Ui) {
        let viewport = ui.ctx().viewport_id();
        let mut passes = passes.lock();
        let is_retry = ui.ctx().current_pass_index() > 0;
        let recent = std::mem::take(&mut passes.recent);
        passes.recent = recent
            .into_iter()
            .filter(|observation| {
                if observation.viewport != viewport {
                    return true;
                }
                if is_retry && let Some(commit) = observation.status.upgrade() {
                    commit.store(DISCARDED, Ordering::Release);
                }
                false
            })
            .collect();
    }

    pub(super) fn on_end_pass(passes: &egui::mutex::Mutex<PendingPasses>, ui: &mut egui::Ui) {
        let viewport = ui.ctx().viewport_id();
        let status = if ui.ctx().will_discard() {
            DISCARDED
        } else {
            COMMITTED
        };
        let mut passes = passes.lock();
        let observations = std::mem::take(&mut passes.pending);
        let mut recent = std::mem::take(&mut passes.recent);
        passes.pending = observations
            .into_iter()
            .filter(|observation| {
                if observation.viewport != viewport {
                    return true;
                }
                if let Some(commit) = observation.status.upgrade() {
                    commit.store(status, Ordering::Release);
                }
                recent.push(Observation {
                    viewport: observation.viewport,
                    status: observation.status.clone(),
                });
                false
            })
            .collect();
        passes.recent = recent;
    }

    pub(super) fn is_pending(&self) -> bool {
        self.0.load(Ordering::Acquire) == PENDING
    }

    pub(super) fn is_discarded(&self) -> bool {
        self.0.load(Ordering::Acquire) == DISCARDED
    }
}
