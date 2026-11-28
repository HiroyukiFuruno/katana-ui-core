use super::super::tab_strip_projection_lease::TabStripSwatchTarget;
use super::{TabStripGroupDescriptor, TabStripRetainedError, TabStripRetainedState, TabStripText};

impl TabStripRetainedState {
    pub(super) fn schedule_popup_changes(
        &mut self,
        ui: &egui::Ui,
        path: &str,
        group: &TabStripGroupDescriptor,
        on_change: bool,
        names: Vec<TabStripText>,
        swatch_activated: bool,
        swatches: Vec<TabStripSwatchTarget>,
        can_batch: bool,
    ) -> Result<(), TabStripRetainedError> {
        if can_batch && !swatches.is_empty() {
            self.schedule_popup_batch(ui, group, names, swatches)?;
            ui.ctx().request_repaint();
        } else if (on_change || !swatch_activated) && !names.is_empty() {
            if on_change {
                self.schedule_popup_rename_changes(ui, group, names)?;
                ui.ctx().request_repaint();
            } else {
                for name in names {
                    self.forward_rename_route(&format!("{path}-popup-rename"), name)?;
                }
            }
        }
        Ok(())
    }

    fn schedule_popup_batch(
        &mut self,
        ui: &egui::Ui,
        group: &TabStripGroupDescriptor,
        names: Vec<TabStripText>,
        swatches: Vec<TabStripSwatchTarget>,
    ) -> Result<(), TabStripRetainedError> {
        let port = self
            .port
            .clone()
            .ok_or(TabStripRetainedError::MissingPort)?;
        let commit = super::pass_commit::TabStripPassCommit::committed();
        commit.watch(ui.ctx());
        let mut operations = names
            .into_iter()
            .map(|name| super::TabStripProposalOperation::RenameGroup {
                group: group.target.clone(),
                name,
            })
            .collect::<Vec<_>>();
        operations.extend(swatches.into_iter().map(|swatch| {
            super::TabStripProposalOperation::RecolorGroup {
                group: group.target.clone(),
                swatch,
            }
        }));
        self.pending_proposal_batch = Some(super::TabStripPendingProposalBatch {
            correlation: self.routes.correlation_for_proposal(),
            port,
            commit,
            operations,
        });
        Ok(())
    }

    fn schedule_popup_rename_changes(
        &mut self,
        ui: &egui::Ui,
        group: &TabStripGroupDescriptor,
        names: Vec<TabStripText>,
    ) -> Result<(), TabStripRetainedError> {
        let port = self
            .port
            .clone()
            .ok_or(TabStripRetainedError::MissingPort)?;
        let commit = super::pass_commit::TabStripPassCommit::committed();
        commit.watch(ui.ctx());
        self.pending_rename_changes = Some(super::TabStripPendingRenameChanges {
            target: group.target.clone(),
            correlation: self.routes.correlation_for_proposal(),
            port,
            commit,
            names,
            before: None,
        });
        Ok(())
    }
}
