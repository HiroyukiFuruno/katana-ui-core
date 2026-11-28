use super::{
    TabStripOverlayState, TabStripRetainedState, TabStripTabTarget, group_for_path,
    group_path_for_target, tab_path_for_target,
};

impl TabStripRetainedState {
    pub(super) fn rebind_overlay(
        &mut self,
        tab_target: Option<TabStripTabTarget>,
        group_target: Option<super::super::TabStripGroupTarget>,
        had_rename_editor: bool,
    ) {
        if let Some(target) = tab_target {
            match tab_path_for_target(&self.projection, &target) {
                Some(path) => {
                    if let TabStripOverlayState::TabMenu { path: current, .. } = &mut self.overlay {
                        *current = path;
                    }
                }
                None => self.overlay = TabStripOverlayState::Closed,
            }
        } else if let Some(target) = group_target {
            self.rebind_group_popup(&target, had_rename_editor);
        }
    }

    fn rebind_group_popup(
        &mut self,
        target: &super::super::TabStripGroupTarget,
        had_rename_editor: bool,
    ) {
        let Some(path) = group_path_for_target(&self.projection, target) else {
            self.overlay = TabStripOverlayState::Closed;
            return;
        };
        let rename_presentation = had_rename_editor
            .then(|| group_for_path(&self.projection, &path))
            .flatten()
            .and_then(|group| {
                group.popup.as_ref().and_then(|popup| {
                    popup
                        .rename_placeholder
                        .as_ref()
                        .map(|placeholder| (group.label.value.clone(), placeholder.value.clone()))
                })
            });
        if had_rename_editor && rename_presentation.is_none() {
            self.overlay = TabStripOverlayState::Closed;
            return;
        }
        let TabStripOverlayState::GroupPopup {
            path: current,
            rename,
            ..
        } = &mut self.overlay
        else {
            return;
        };
        *current = path;
        if let (Some(draft), Some((label, placeholder))) = (rename, rename_presentation) {
            **draft = super::super::TabStripRenameDraft::new(&label, &placeholder);
            self.pending_rename_start = None;
            self.pending_rename_changes = None;
        }
    }
}

#[cfg(test)]
#[path = "overlay_tests.rs"]
mod tests;
