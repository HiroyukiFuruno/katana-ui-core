use super::NavigationDiscardReplay;

use crate::egui::text_command_surface::navigation_projection::{
    NavigationActionPort, NavigationPort, NavigationPortError, NavigationSubmission,
    NavigationTarget,
};

use std::{cell::Cell, rc::Rc};

struct Port(Rc<std::cell::RefCell<Vec<String>>>);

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
            replay
                .record_current_pass(ui.ctx(), vec![port.submit(NavigationTarget::new("latest"))]);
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

fn request_foreign_discard(context: &egui::Context) {
    let mut output = context.run_ui(secondary_viewport_input(), |ui| {
        ui.ctx().request_discard("foreign viewport");
    });
    output.textures_delta.clear();
}

fn forward_all(submissions: Vec<NavigationSubmission>) {
    for submission in submissions {
        submission.forward().expect("current navigation port");
    }
}

#[path = "tests/viewport_root_foreign.rs"]
mod viewport_root_foreign;
use viewport_root_foreign::{
    advance_root_viewport, commit_foreign_viewport, request_root_discard, secondary_viewport_input,
    take_foreign_replay,
};
