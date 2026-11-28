use super::super::{
    TAB_GAP_PX, TabStripDropCandidate, TabStripDropCandidateKind, TabStripGroupDescriptor,
    TabStripLabelRender, TabStripOverlayState, TabStripRenameDraft, TabStripRetainedError,
    TabStripRetainedState,
};

impl TabStripRetainedState {
    pub(in super::super) fn update_group_drag(
        &mut self,
        ui: &egui::Ui,
        group: &TabStripGroupDescriptor,
        label: &TabStripLabelRender,
    ) -> Result<(), TabStripRetainedError> {
        self.group_drag_candidates.push(TabStripDropCandidate {
            bounds: label.bounds,
            kind: TabStripDropCandidateKind::Group(group.target.copy_for_route()),
        });
        if label.drag_started {
            self.start_group_drag(group, label.bounds, ui)?;
        }
        if label.drag_stopped
            && self
                .group_drag
                .as_ref()
                .is_some_and(|drag| drag.source == group.target)
        {
            self.group_drag_release_pending = true;
        }
        Ok(())
    }
    pub(in super::super) fn project_inline_group_rename(
        &mut self,
        group: &TabStripGroupDescriptor,
        path: &str,
        bounds: egui::Rect,
    ) -> Result<(), TabStripRetainedError> {
        if let Some(popup) = group.popup.as_ref()
            && popup.request_inline_rename
            && (!group.capabilities.renamable || popup.rename_placeholder.is_none())
        {
            return Err(TabStripRetainedError::InvalidInlineRenameRequest);
        }
        if group.capabilities.renamable
            && group.popup.as_ref().is_some_and(|popup| {
                popup.request_inline_rename && popup.rename_placeholder.is_some()
            })
            && !self
                .inline_rename_consumed
                .iter()
                .any(|target| target == &group.target)
            && let TabStripOverlayState::GroupPopup {
                path: current,
                rename: Some(draft),
                ..
            } = &mut self.overlay
            && current == path
        {
            draft.requested_start = true;
        }
        self.open_projected_group_rename(group, path, bounds);
        Ok(())
    }
    fn open_projected_group_rename(
        &mut self,
        group: &TabStripGroupDescriptor,
        path: &str,
        bounds: egui::Rect,
    ) {
        if matches!(self.overlay, TabStripOverlayState::Closed)
            && group.capabilities.renamable
            && let Some(popup) = group.popup.as_ref()
            && popup.request_inline_rename
            && let Some(placeholder) = popup.rename_placeholder.as_ref()
            && !self
                .inline_rename_consumed
                .iter()
                .any(|target| target == &group.target)
        {
            let mut draft = TabStripRenameDraft::new(&group.label.value, &placeholder.value);
            draft.requested_start = true;
            self.overlay = TabStripOverlayState::GroupPopup {
                path: path.to_owned(),
                anchor: egui::pos2(bounds.min.x, bounds.max.y + TAB_GAP_PX),
                submenu_path: Vec::new(),
                rename: Some(Box::new(draft)),
            };
        }
    }
    pub(in super::super) fn open_group_secondary_popup(
        &mut self,
        group: &TabStripGroupDescriptor,
        path: &str,
        label: &TabStripLabelRender,
    ) {
        if label.secondary_clicked && group.capabilities.menu_available && group.popup.is_some() {
            self.overlay_input.opened_by_secondary = Some((path.to_owned(), label.bounds));
            self.overlay = TabStripOverlayState::GroupPopup {
                path: path.to_owned(),
                anchor: egui::pos2(label.bounds.min.x, label.bounds.max.y + TAB_GAP_PX),
                submenu_path: Vec::new(),
                rename: group.popup.as_ref().and_then(|popup| {
                    if !group.capabilities.renamable {
                        return None;
                    }
                    popup.rename_placeholder.as_ref().map(|placeholder| {
                        Box::new(TabStripRenameDraft::new(
                            &group.label.value,
                            &placeholder.value,
                        ))
                    })
                }),
            };
        }
    }
}
