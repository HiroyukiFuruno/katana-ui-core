use super::*;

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

pub(super) fn discard_foreign_viewport(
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

pub(super) fn advance_root_viewport(context: &egui::Context) {
    let mut output = context.run_ui(root_viewport_input(), |_| {});
    output.textures_delta.clear();
}

pub(super) fn commit_foreign_viewport(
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

pub(super) fn request_root_discard(context: &egui::Context) {
    let mut output = context.run_ui(root_viewport_input(), |ui| {
        ui.ctx().request_discard("root viewport");
    });
    output.textures_delta.clear();
}

pub(super) fn take_foreign_replay(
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

pub(super) fn secondary_viewport_input() -> egui::RawInput {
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

pub(super) fn root_viewport_input() -> egui::RawInput {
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

pub(super) fn secondary_viewport() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("navigation-discard-replay-secondary")
}
