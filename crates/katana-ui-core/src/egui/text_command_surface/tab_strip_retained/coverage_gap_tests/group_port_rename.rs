use super::*;

impl TabStripProposalPort for Port {
    fn inline_rename_started(
        &mut self,
        receipt: TabStripInlineRenameStarted,
    ) -> Result<(), TabStripProposalPortError> {
        self.0.borrow_mut().starts.push(receipt.group());
        Ok(())
    }
    fn forward_proposal(
        &mut self,
        _proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        self.0.borrow_mut().proposals += 1;
        Ok(())
    }
}

impl TabStripProposalPort for RejectingRenamePort {
    fn inline_rename_started(
        &mut self,
        _receipt: TabStripInlineRenameStarted,
    ) -> Result<(), TabStripProposalPortError> {
        Err(TabStripProposalPortError::Rejected)
    }

    fn forward_proposal(
        &mut self,
        _proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        Err(TabStripProposalPortError::Rejected)
    }
}

pub(super) fn group(target: &TabStripGroupTarget, rename: bool) -> TabStripGroupDescriptor {
    let group = TabStripGroupDescriptor::new(target.clone(), TabStripText::new("Group"))
        .capabilities(TabStripGroupCapabilities::new().renamable(rename));
    if rename {
        group.popup(
            TabStripGroupPopupPresentation::new().rename_placeholder(TabStripText::new("Name")),
        )
    } else {
        group
    }
}

pub(super) fn state(projection: TabStripProjection) -> TabStripRetainedState {
    let config = PlatformTextRasterConfig::default();
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
    TabStripRetainedState::from_lease(TabStripProjectionLease::new(projection), catalog, config)
        .expect("state")
}

pub(super) fn popup() -> TabStripOverlayState {
    TabStripOverlayState::GroupPopup {
        path: "root-group-0".into(),
        anchor: egui::Pos2::ZERO,
        submenu_path: Vec::new(),
        rename: None,
    }
}

#[test]
fn pending_receipts_wait_for_pass_and_invalidated_start_preserves_other_group() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"target");
    let other = TabStripGroupTarget::from_opaque_bytes(b"other");
    let corr = TabStripCorrelation::from_opaque_bytes(b"correlation");
    let projection = TabStripProjection::new(1, corr.clone())
        .group(group(&target, true))
        .group(group(&other, true));
    let mut state = state(projection);
    let seen = Rc::new(RefCell::new(Seen::default()));
    let port = TabStripProposalPortHandle::new(Port(Rc::clone(&seen)));
    state.inline_rename_consumed = vec![target.clone(), other.clone()];
    state.overlay = popup();
    let context = egui::Context::default();
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        let commit = pass_commit::TabStripPassCommit::committed();
        commit.watch(ui.ctx());
        state.pending_rename_start = Some(TabStripPendingRenameStart {
            target: target.clone(),
            correlation: corr.clone(),
            port: port.clone(),
            commit: commit.clone(),
        });
        state.pending_rename_changes = Some(TabStripPendingRenameChanges {
            target: target.clone(),
            correlation: corr.clone(),
            port: port.clone(),
            commit,
            names: vec![TabStripText::new("changed")],
            before: Some(popup()),
        });
        state.flush_rename_start().expect("pending start");
        state.flush_rename_changes().expect("pending change");
        assert!(state.pending_rename_start.is_some());
        assert!(state.pending_rename_changes.is_some());
        assert!(seen.borrow().starts.is_empty());
        assert_eq!(seen.borrow().proposals, 0);
    });
    output.textures_delta.clear();
    state.projection = TabStripProjection::new(
        2,
        TabStripCorrelation::from_opaque_bytes(b"new correlation"),
    )
    .group(group(&other, true));
    state.flush_rename_start().expect("invalid start");
    state.flush_rename_changes().expect("invalid change");
    assert_eq!(state.inline_rename_consumed, vec![other]);
    assert!(matches!(state.overlay, TabStripOverlayState::Closed));
    assert!(seen.borrow().starts.is_empty());
    assert_eq!(seen.borrow().proposals, 0);
}

#[test]
fn group_popup_preserves_the_pre_render_overlay_for_pending_rename_changes() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"target");
    let correlation = TabStripCorrelation::from_opaque_bytes(b"correlation");
    let mut state =
        state(TabStripProjection::new(1, correlation.clone()).group(group(&target, true)));
    let projection = TabStripProjection::new(1, correlation.clone()).group(group(&target, true));
    let port = TabStripProposalPortHandle::new(RejectingRenamePort);
    state.overlay = popup();
    state.pending_rename_changes = Some(TabStripPendingRenameChanges {
        target,
        correlation,
        port,
        commit: pass_commit::TabStripPassCommit::committed(),
        names: vec![TabStripText::new("renamed")],
        before: None,
    });
    let context = egui::Context::default();
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        state
            .render_overlay(ui, &projection)
            .expect("group popup should render");
    });
    output.textures_delta.clear();

    assert!(matches!(
        state
            .pending_rename_changes
            .as_ref()
            .and_then(|pending| pending.before.as_ref()),
        Some(TabStripOverlayState::GroupPopup { path, .. }) if path == "root-group-0"
    ));
}
