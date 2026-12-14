use super::*;

#[test]
fn rename_route_rejects_an_unknown_path() {
    let correlation = TabStripCorrelation::from_opaque_bytes(b"missing-route");
    let mut retained = state(TabStripProjection::new(1, correlation));

    assert!(matches!(
        retained.forward_rename_route("unknown-group", TabStripText::new("new name")),
        Err(TabStripRetainedError::MissingRoute)
    ));
}

#[test]
fn rename_delivery_propagates_rejected_start_and_change_for_valid_group() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"target");
    let correlation = TabStripCorrelation::from_opaque_bytes(b"correlation");
    let port = TabStripProposalPortHandle::new(RejectingRenamePort);

    let mut start_state =
        state(TabStripProjection::new(1, correlation.clone()).group(group(&target, true)));
    start_state.pending_rename_start = Some(TabStripPendingRenameStart {
        target: target.clone(),
        correlation: correlation.clone(),
        port: port.clone(),
        commit: pass_commit::TabStripPassCommit::committed(),
    });
    assert!(matches!(
        start_state.flush_rename_start(),
        Err(TabStripRetainedError::Port(
            TabStripProposalPortError::Rejected
        ))
    ));

    let mut change_state =
        state(TabStripProjection::new(1, correlation.clone()).group(group(&target, true)));
    change_state.pending_rename_changes = Some(TabStripPendingRenameChanges {
        target,
        correlation,
        port,
        commit: pass_commit::TabStripPassCommit::committed(),
        names: vec![TabStripText::new("renamed")],
        before: Some(popup()),
    });
    assert!(matches!(
        change_state.flush_rename_changes(),
        Err(TabStripRetainedError::Port(
            TabStripProposalPortError::Rejected
        ))
    ));
}

#[test]
fn rename_delivery_rejects_stale_correlation_and_unroutable_group_target() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"target");
    let correlation = TabStripCorrelation::from_opaque_bytes(b"correlation");
    let seen = Rc::new(RefCell::new(Seen::default()));
    let port = TabStripProposalPortHandle::new(Port(Rc::clone(&seen)));
    let mut stale_state =
        state(TabStripProjection::new(1, correlation.clone()).group(group(&target, true)));
    stale_state.inline_rename_consumed = vec![target.clone()];
    stale_state.overlay = popup();
    stale_state.pending_rename_start = Some(TabStripPendingRenameStart {
        target: target.clone(),
        correlation: TabStripCorrelation::from_opaque_bytes(b"stale correlation"),
        port: port.clone(),
        commit: pass_commit::TabStripPassCommit::committed(),
    });
    stale_state
        .flush_rename_start()
        .expect("stale start is ignored");
    assert!(stale_state.inline_rename_consumed.is_empty());
    assert!(matches!(stale_state.overlay, TabStripOverlayState::Closed));

    let mut missing_target_state =
        state(TabStripProjection::new(1, correlation.clone()).group(group(&target, true)));
    missing_target_state.pending_rename_changes = Some(TabStripPendingRenameChanges {
        target: TabStripGroupTarget::from_opaque_bytes(b"missing target"),
        correlation,
        port,
        commit: pass_commit::TabStripPassCommit::committed(),
        names: vec![TabStripText::new("renamed")],
        before: Some(popup()),
    });
    missing_target_state
        .flush_rename_changes()
        .expect("unroutable change is ignored");
    assert_eq!(seen.borrow().proposals, 0);
}

#[test]
fn discarded_rename_start_clears_the_consumed_target() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"discarded-start");
    let correlation = TabStripCorrelation::from_opaque_bytes(b"discarded-correlation");
    let mut state =
        state(TabStripProjection::new(1, correlation.clone()).group(group(&target, true)));
    let port = TabStripProposalPortHandle::new(Port(Rc::new(RefCell::new(Seen::default()))));
    state.inline_rename_consumed.push(target.clone());
    let context = egui::Context::default();
    context.options_mut(|options| options.max_passes = NonZeroUsize::new(2).expect("passes"));
    let mut first = true;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        if first {
            first = false;
            let commit = pass_commit::TabStripPassCommit::committed();
            commit.watch(ui.ctx());
            state.pending_rename_start = Some(TabStripPendingRenameStart {
                target: target.clone(),
                correlation: correlation.clone(),
                port: port.clone(),
                commit,
            });
            state.flush_rename_start().expect("pending start");
            ui.ctx().request_discard("rename start was replaced");
        } else {
            state.flush_rename_start().expect("discarded start");
        }
    });
    output.textures_delta.clear();
    assert!(!first);
    assert!(state.inline_rename_consumed.is_empty());
    assert!(state.pending_rename_start.is_none());
}

#[test]
fn discarded_rename_change_restores_the_valid_popup_path() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"discarded-change");
    let correlation = TabStripCorrelation::from_opaque_bytes(b"discarded-change-correlation");
    let mut state =
        state(TabStripProjection::new(1, correlation.clone()).group(group(&target, true)));
    let port = TabStripProposalPortHandle::new(Port(Rc::new(RefCell::new(Seen::default()))));
    let context = egui::Context::default();
    context.options_mut(|options| options.max_passes = NonZeroUsize::new(2).expect("passes"));
    let mut first = true;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        if first {
            first = false;
            let commit = pass_commit::TabStripPassCommit::committed();
            commit.watch(ui.ctx());
            state.pending_rename_changes = Some(TabStripPendingRenameChanges {
                target: target.clone(),
                correlation: correlation.clone(),
                port: port.clone(),
                commit,
                names: vec![TabStripText::new("changed")],
                before: Some(popup()),
            });
            ui.ctx().request_discard("rename change was replaced");
        } else {
            state.flush_rename_changes().expect("discarded change");
        }
    });
    output.textures_delta.clear();
    assert!(!first);
    assert!(
        matches!(state.overlay, TabStripOverlayState::GroupPopup { ref path, .. } if path == "root-group-0")
    );
}

#[test]
fn nearest_drop_filters_group_candidates_and_preserves_visible_partial_boundary() {
    let first = TabStripTabTarget::from_opaque_bytes(b"first");
    let hidden = TabStripTabTarget::from_opaque_bytes(b"hidden");
    let mut state = state(TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"corr"),
    ));
    state.drag_candidates = vec![
        TabStripDropCandidate {
            kind: TabStripDropCandidateKind::Group(TabStripGroupTarget::from_opaque_bytes(
                b"group",
            )),
            bounds: egui::Rect::from_min_max(egui::pos2(-20.0, 0.0), egui::pos2(0.0, 20.0)),
        },
        TabStripDropCandidate {
            kind: TabStripDropCandidateKind::Tab(first.clone()),
            bounds: egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(40.0, 20.0)),
        },
        TabStripDropCandidate {
            kind: TabStripDropCandidateKind::Tab(hidden),
            bounds: egui::Rect::from_min_max(egui::pos2(80.0, 0.0), egui::pos2(120.0, 20.0)),
        },
    ];
    let viewport = egui::Rect::from_min_max(egui::pos2(10.0, 0.0), egui::pos2(35.0, 20.0));
    let before = state
        .resolve_nearest_tab_drop(10.0, true, viewport)
        .expect("visible left edge");
    assert!(matches!(before.destination, TabStripTabPlacement::Before(value) if value == first));
    let after = state
        .resolve_nearest_tab_drop(50.0, true, viewport)
        .expect("visible right edge");
    assert!(matches!(after.destination, TabStripTabPlacement::After(value) if value == first));
    assert_eq!(after.indicator.center().x, viewport.max.x);
}
