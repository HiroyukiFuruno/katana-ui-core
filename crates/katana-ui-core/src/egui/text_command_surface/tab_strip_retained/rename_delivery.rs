use super::{
    TabStripOverlayState, TabStripRetainedError, TabStripRetainedState, TabStripText,
    support::{group_for_path, group_path_for_target},
};

impl TabStripRetainedState {
    pub(super) fn flush_rename_start(&mut self) -> Result<(), TabStripRetainedError> {
        let Some(mut pending) = self.pending_rename_start.take() else {
            return Ok(());
        };
        if pending.commit.is_discarded() {
            self.inline_rename_consumed
                .retain(|target| target != &pending.target);
            self.overlay = TabStripOverlayState::Closed;
            return Ok(());
        }
        if !pending.commit.is_committed() {
            self.pending_rename_start = Some(pending);
            return Ok(());
        }
        let valid =
            valid_rename_path(&self.projection, &pending.target, &pending.correlation).is_some();
        if !valid {
            self.inline_rename_consumed
                .retain(|target| target != &pending.target);
            self.overlay = TabStripOverlayState::Closed;
            return Ok(());
        }
        {
            pending
                .port
                .forward_inline_rename_started(
                    super::tab_strip_proposal_port::TabStripInlineRenameStarted::new(
                        pending.target,
                        pending.correlation,
                    ),
                )
                .map_err(TabStripRetainedError::Port)?;
        }
        Ok(())
    }

    pub(super) fn flush_rename_changes(&mut self) -> Result<(), TabStripRetainedError> {
        let Some(mut pending) = self.pending_rename_changes.take() else {
            return Ok(());
        };
        if pending.commit.is_discarded() {
            let path = valid_rename_path(&self.projection, &pending.target, &pending.correlation);
            self.overlay = discarded_rename_overlay(pending.before, path);
            return Ok(());
        }
        if !pending.commit.is_committed() {
            self.pending_rename_changes = Some(pending);
            return Ok(());
        }
        let valid =
            valid_rename_path(&self.projection, &pending.target, &pending.correlation).is_some();
        if valid {
            for name in pending.names {
                self.next_nonce = self.next_nonce.saturating_add(1);
                let operation = super::TabStripProposalOperation::RenameGroup {
                    group: pending.target.clone(),
                    name,
                };
                let proposal = super::TabStripProposal::new(
                    self.next_nonce,
                    pending.correlation.clone(),
                    operation,
                )
                .with_origin(super::tab_strip_proposal_port::TabStripProposalOrigin::GroupPopup);
                pending
                    .port
                    .forward_once(proposal)
                    .map_err(TabStripRetainedError::Port)?;
            }
        }
        Ok(())
    }

    pub(super) fn flush_proposal_batch(&mut self) -> Result<(), TabStripRetainedError> {
        let Some(mut pending) = self.pending_proposal_batch.take() else {
            return Ok(());
        };
        if pending.commit.is_discarded() {
            return Ok(());
        }
        if !pending.commit.is_committed() {
            self.pending_proposal_batch = Some(pending);
            return Ok(());
        }
        if !pending.operations.iter().all(|operation| {
            valid_batch_operation(&self.projection, &pending.correlation, operation)
        }) {
            return Ok(());
        }
        let proposals = pending
            .operations
            .drain(..)
            .map(|operation| {
                self.next_nonce = self.next_nonce.saturating_add(1);
                super::TabStripProposal::new(
                    self.next_nonce,
                    pending.correlation.clone(),
                    operation,
                )
                .with_origin(super::tab_strip_proposal_port::TabStripProposalOrigin::GroupPopup)
            })
            .collect();
        pending
            .port
            .forward_batch_once(super::tab_strip_proposal_port::TabStripProposalBatch::new(
                proposals,
            ))
            .map_err(TabStripRetainedError::Port)
    }

    pub(super) fn forward_rename_route(
        &mut self,
        path: &str,
        name: TabStripText,
    ) -> Result<(), TabStripRetainedError> {
        let (correlation, operation) = self
            .routes
            .rename_proposal_for(path, name)
            .ok_or(TabStripRetainedError::MissingRoute)?;
        self.forward_proposal_with_origin(
            correlation,
            operation,
            super::tab_strip_proposal_port::TabStripProposalOrigin::GroupPopup,
        )
    }
}

fn valid_batch_operation(
    projection: &super::TabStripProjection,
    correlation: &super::tab_strip_projection_lease::TabStripCorrelation,
    operation: &super::TabStripProposalOperation,
) -> bool {
    if &projection.correlation != correlation {
        return false;
    }
    match operation {
        super::TabStripProposalOperation::RenameGroup { group, .. } => {
            valid_rename_path(projection, group, correlation).is_some()
        }
        super::TabStripProposalOperation::RecolorGroup { group, swatch } => {
            group_path_for_target(projection, group)
                .and_then(|path| group_for_path(projection, &path))
                .is_some_and(|candidate| {
                    candidate.swatches.iter().any(|item| item.target == *swatch)
                })
        }
        _ => false,
    }
}

fn discarded_rename_overlay(
    before: Option<TabStripOverlayState>,
    path: Option<String>,
) -> TabStripOverlayState {
    match (before, path) {
        (
            Some(TabStripOverlayState::GroupPopup {
                anchor,
                submenu_path,
                rename,
                ..
            }),
            Some(path),
        ) => TabStripOverlayState::GroupPopup {
            path,
            anchor,
            submenu_path,
            rename,
        },
        _ => TabStripOverlayState::Closed,
    }
}

fn valid_rename_path(
    projection: &super::TabStripProjection,
    target: &super::TabStripGroupTarget,
    correlation: &super::tab_strip_projection_lease::TabStripCorrelation,
) -> Option<String> {
    if &projection.correlation != correlation {
        return None;
    }
    let path = super::support::group_path_for_target(projection, target)?;
    let group = super::support::group_for_path(projection, &path)?;
    if group.capabilities.renamable
        && group
            .popup
            .as_ref()
            .is_some_and(|popup| popup.rename_placeholder.is_some())
    {
        Some(path)
    } else {
        None
    }
}
