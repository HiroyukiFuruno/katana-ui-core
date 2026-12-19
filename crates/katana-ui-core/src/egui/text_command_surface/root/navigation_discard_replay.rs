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

#[cfg(test)]
#[path = "navigation_discard_replay/tests.rs"]
mod tests;

#[path = "navigation_discard_replay/pass_commit.rs"]
mod pass_commit;
