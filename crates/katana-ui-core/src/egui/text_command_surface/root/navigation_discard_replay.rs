use super::super::navigation_projection::NavigationSubmission;
use std::sync::{
    Arc, Weak,
    atomic::{AtomicU8, Ordering},
};

const PENDING: u8 = 0;
const COMMITTED: u8 = 1;
const DISCARDED: u8 = 2;

#[derive(Clone)]
struct PassCommit(Arc<AtomicU8>);

struct Observation {
    viewport: egui::ViewportId,
    status: Weak<AtomicU8>,
}

#[derive(Default)]
struct PendingPasses {
    pending: Vec<Observation>,
    recent: Vec<Observation>,
}

struct PendingNavigation {
    viewport: egui::ViewportId,
    commit: PassCommit,
    submissions: Vec<NavigationSubmission>,
}

#[derive(Default)]
pub(super) struct NavigationDiscardReplay {
    pending: Vec<PendingNavigation>,
}

impl NavigationDiscardReplay {
    pub(super) fn take_replay(&mut self, context: &egui::Context) -> Vec<NavigationSubmission> {
        let Some(index) = self
            .pending
            .iter()
            .position(|pending| pending.viewport == context.viewport_id())
        else {
            return Vec::new();
        };
        let pending = self.pending.swap_remove(index);
        if pending.commit.is_pending() {
            self.pending.push(pending);
            return Vec::new();
        }
        if pending.commit.is_discarded() {
            pending.submissions
        } else {
            Vec::new()
        }
    }

    pub(super) fn record_current_pass(
        &mut self,
        context: &egui::Context,
        submissions: Vec<NavigationSubmission>,
    ) {
        if submissions.is_empty() {
            return;
        }
        let commit = PassCommit::pending(context);
        self.pending
            .retain(|pending| pending.viewport != context.viewport_id());
        self.pending.push(PendingNavigation {
            viewport: context.viewport_id(),
            commit,
            submissions,
        });
    }

    pub(super) fn merge_current_pass(
        replayed: Vec<NavigationSubmission>,
        current: Vec<NavigationSubmission>,
    ) -> Vec<NavigationSubmission> {
        let mut current = current.into_iter().map(Some).collect::<Vec<_>>();
        let mut merged = replayed
            .into_iter()
            .map(|replayed| {
                current
                    .iter_mut()
                    .find_map(|candidate| {
                        candidate
                            .as_ref()
                            .is_some_and(|current| current.same_route(&replayed))
                            .then(|| candidate.take())
                            .flatten()
                    })
                    .unwrap_or(replayed)
            })
            .collect::<Vec<_>>();
        merged.extend(current.into_iter().flatten());
        merged
    }
}

impl PassCommit {
    fn pending(context: &egui::Context) -> Self {
        let commit = Self(Arc::new(AtomicU8::new(PENDING)));
        let (passes, install) = Self::passes(context);
        Self::watch(&passes, context, &commit);
        if install {
            Self::install_callbacks(context, passes);
        }
        commit
    }

    fn passes(context: &egui::Context) -> (Arc<egui::mutex::Mutex<PendingPasses>>, bool) {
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

    fn watch(
        passes: &Arc<egui::mutex::Mutex<PendingPasses>>,
        context: &egui::Context,
        commit: &Self,
    ) {
        passes.lock().pending.push(Observation {
            viewport: context.viewport_id(),
            status: Arc::downgrade(&commit.0),
        });
    }

    fn install_callbacks(context: &egui::Context, passes: Arc<egui::mutex::Mutex<PendingPasses>>) {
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

    fn on_begin_pass(passes: &egui::mutex::Mutex<PendingPasses>, ui: &mut egui::Ui) {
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

    fn on_end_pass(passes: &egui::mutex::Mutex<PendingPasses>, ui: &mut egui::Ui) {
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

    fn is_pending(&self) -> bool {
        self.0.load(Ordering::Acquire) == PENDING
    }

    fn is_discarded(&self) -> bool {
        self.0.load(Ordering::Acquire) == DISCARDED
    }
}

#[cfg(test)]
mod tests {
    use super::NavigationDiscardReplay;
    use crate::egui::text_command_surface::navigation_projection::{
        NavigationActionPort, NavigationPort, NavigationPortError, NavigationSubmission,
        NavigationTarget,
    };
    use std::{cell::Cell, rc::Rc};

    struct Port(Rc<std::cell::RefCell<Vec<String>>>);

    impl NavigationActionPort for Port {
        fn activate(&mut self, target: NavigationTarget) -> Result<(), NavigationPortError> {
            self.0.borrow_mut().push(target.as_str().to_owned());
            Ok(())
        }
    }

    #[test]
    fn merged_routes_preserve_unconsumed_cached_submissions_without_duplicates() {
        let active = Rc::new(Cell::new(true));
        let port = NavigationPort::new(&active, Port(Rc::new(std::cell::RefCell::new(Vec::new()))));
        let cached_first = port.submit(NavigationTarget::new("keyboard"));
        let cached_second = port.submit(NavigationTarget::new("accesskit"));
        let current_second = port.submit(NavigationTarget::new("accesskit"));
        let merged = NavigationDiscardReplay::merge_current_pass(
            vec![cached_first.clone(), cached_second],
            vec![current_second.clone()],
        );
        assert_eq!(merged.len(), 2);
        assert!(merged[0].same_route(&cached_first));
        assert!(merged[1].same_route(&current_second));
    }

    #[test]
    fn replay_state_stays_with_its_retained_root() {
        let context = egui::Context::default();
        let active = Rc::new(Cell::new(true));
        let port = NavigationPort::new(&active, Port(Rc::new(std::cell::RefCell::new(Vec::new()))));
        let mut first = NavigationDiscardReplay::default();
        let mut second = NavigationDiscardReplay::default();
        let mut recovered = Vec::new();
        let mut pass = 0;
        let mut output = context.run_ui(Default::default(), |ui| {
            if pass == 0 {
                first.record_current_pass(
                    ui.ctx(),
                    vec![port.submit(NavigationTarget::new("first-root"))],
                );
                ui.ctx().request_discard("root isolation");
            } else {
                assert!(second.take_replay(ui.ctx()).is_empty());
                recovered = first.take_replay(ui.ctx());
            }
            pass += 1;
        });
        output.textures_delta.clear();
        assert_eq!(pass, 2);
        assert_eq!(recovered.len(), 1);
    }

    #[test]
    fn coverage_regression_foreign_viewport_recent_replay_dispatches_ordered_submissions() {
        let context = egui::Context::default();
        let active = Rc::new(Cell::new(true));
        let log = Rc::new(std::cell::RefCell::new(Vec::new()));
        let port = NavigationPort::new(&active, Port(Rc::clone(&log)));
        let mut replay = NavigationDiscardReplay::default();
        discard_foreign_viewport(
            &context,
            &mut replay,
            vec![
                port.submit(NavigationTarget::new("first")),
                port.submit(NavigationTarget::new("second")),
            ],
        );
        advance_root_viewport(&context);
        forward_all(take_foreign_replay(&context, &mut replay));
        assert_eq!(&*log.borrow(), &["first", "second"]);
    }

    #[test]
    fn foreign_viewport_does_not_consume_root_replay() {
        let context = egui::Context::default();
        let active = Rc::new(Cell::new(true));
        let port = NavigationPort::new(&active, Port(Rc::new(std::cell::RefCell::new(Vec::new()))));
        let mut replay = NavigationDiscardReplay::default();
        replay.record_current_pass(
            &context,
            vec![port.submit(NavigationTarget::new("root-viewport"))],
        );
        request_foreign_discard(&context);
        assert!(replay.take_replay(&context).is_empty());
        request_root_discard(&context);
        assert_eq!(replay.take_replay(&context).len(), 1);
    }

    #[test]
    fn coverage_regression_committed_foreign_recent_replays_no_duplicate_after_root_pass() {
        let context = egui::Context::default();
        let active = Rc::new(Cell::new(true));
        let log = Rc::new(std::cell::RefCell::new(Vec::new()));
        let port = NavigationPort::new(&active, Port(Rc::clone(&log)));
        let mut replay = NavigationDiscardReplay::default();
        let submissions = vec![
            port.submit(NavigationTarget::new("first")),
            port.submit(NavigationTarget::new("second")),
        ];
        commit_foreign_viewport(&context, &mut replay, submissions.clone());
        forward_all(submissions);
        advance_root_viewport(&context);
        assert!(!replay.pending[0].commit.is_discarded());
        assert!(take_foreign_replay(&context, &mut replay).is_empty());
        assert_eq!(&*log.borrow(), &["first", "second"]);
    }

    #[test]
    fn coverage_regression_late_discard_replays_once_on_retry_pass() {
        let context = egui::Context::default();
        let active = Rc::new(Cell::new(true));
        let log = Rc::new(std::cell::RefCell::new(Vec::new()));
        let port = NavigationPort::new(&active, Port(Rc::clone(&log)));
        let mut replay = NavigationDiscardReplay::default();
        let mut submissions = Some(vec![port.submit(NavigationTarget::new("late"))]);
        let mut replayed = Vec::new();
        let late_discard = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        let mut output = context.run_ui(Default::default(), |ui| {
            if let Some(submissions) = submissions.take() {
                replay.record_current_pass(ui.ctx(), submissions);
                let late_discard = std::sync::Arc::clone(&late_discard);
                ui.ctx().on_end_pass(
                    "test late navigation discard",
                    std::sync::Arc::new(move |ui| {
                        if late_discard.swap(false, std::sync::atomic::Ordering::AcqRel) {
                            ui.ctx().request_discard("late navigation discard");
                        }
                    }),
                );
            } else {
                replayed = replay.take_replay(ui.ctx());
            }
        });
        output.textures_delta.clear();
        forward_all(replayed);
        assert_eq!(&*log.borrow(), &["late"]);
    }

    #[test]
    fn coverage_regression_replacing_same_viewport_pass_replays_only_latest_submission() {
        let context = egui::Context::default();
        let active = Rc::new(Cell::new(true));
        let log = Rc::new(std::cell::RefCell::new(Vec::new()));
        let port = NavigationPort::new(&active, Port(Rc::clone(&log)));
        let mut replay = NavigationDiscardReplay::default();
        let mut replayed = Vec::new();
        let mut pass = 0;
        let mut output = context.run_ui(Default::default(), |ui| {
            if pass == 0 {
                replay.record_current_pass(
                    ui.ctx(),
                    vec![port.submit(NavigationTarget::new("superseded"))],
                );
                replay.record_current_pass(
                    ui.ctx(),
                    vec![port.submit(NavigationTarget::new("latest"))],
                );
                ui.ctx()
                    .request_discard("replace same viewport navigation pass");
            } else {
                replayed = replay.take_replay(ui.ctx());
            }
            pass += 1;
        });
        output.textures_delta.clear();
        forward_all(replayed);
        assert_eq!(pass, 2);
        assert_eq!(&*log.borrow(), &["latest"]);
    }

    fn discard_foreign_viewport(
        context: &egui::Context,
        replay: &mut NavigationDiscardReplay,
        submissions: Vec<NavigationSubmission>,
    ) {
        let mut submissions = Some(submissions);
        let mut output = context.run_ui(secondary_viewport_input(), |ui| {
            if let Some(submissions) = submissions.take() {
                replay.record_current_pass(ui.ctx(), submissions);
                ui.ctx().request_discard("foreign viewport");
            }
        });
        output.textures_delta.clear();
    }

    fn advance_root_viewport(context: &egui::Context) {
        let mut output = context.run_ui(root_viewport_input(), |_| {});
        output.textures_delta.clear();
    }

    fn commit_foreign_viewport(
        context: &egui::Context,
        replay: &mut NavigationDiscardReplay,
        submissions: Vec<NavigationSubmission>,
    ) {
        let mut submissions = Some(submissions);
        let mut output = context.run_ui(secondary_viewport_input(), |ui| {
            if let Some(submissions) = submissions.take() {
                replay.record_current_pass(ui.ctx(), submissions);
            }
        });
        output.textures_delta.clear();
    }

    fn request_foreign_discard(context: &egui::Context) {
        let mut output = context.run_ui(secondary_viewport_input(), |ui| {
            ui.ctx().request_discard("foreign viewport");
        });
        output.textures_delta.clear();
    }

    fn request_root_discard(context: &egui::Context) {
        let mut output = context.run_ui(root_viewport_input(), |ui| {
            ui.ctx().request_discard("root viewport");
        });
        output.textures_delta.clear();
    }

    fn take_foreign_replay(
        context: &egui::Context,
        replay: &mut NavigationDiscardReplay,
    ) -> Vec<NavigationSubmission> {
        let mut submissions = Vec::new();
        let mut output = context.run_ui(secondary_viewport_input(), |ui| {
            submissions = replay.take_replay(ui.ctx());
        });
        output.textures_delta.clear();
        submissions
    }

    fn forward_all(submissions: Vec<NavigationSubmission>) {
        for submission in submissions {
            submission.forward().expect("current navigation port");
        }
    }

    fn secondary_viewport_input() -> egui::RawInput {
        let viewport = secondary_viewport();
        let mut input = egui::RawInput {
            viewport_id: viewport,
            ..Default::default()
        };
        input.viewports.insert(
            viewport,
            egui::ViewportInfo {
                parent: Some(egui::ViewportId::ROOT),
                ..Default::default()
            },
        );
        input
    }

    fn root_viewport_input() -> egui::RawInput {
        let mut input = egui::RawInput::default();
        input.viewports.insert(
            secondary_viewport(),
            egui::ViewportInfo {
                parent: Some(egui::ViewportId::ROOT),
                ..Default::default()
            },
        );
        input
    }

    fn secondary_viewport() -> egui::ViewportId {
        egui::ViewportId::from_hash_of("navigation-discard-replay-secondary")
    }
}
