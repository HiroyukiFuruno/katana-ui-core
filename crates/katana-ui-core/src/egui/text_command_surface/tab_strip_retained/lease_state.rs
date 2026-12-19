mod overlay;

use super::support::{group_for_path, group_path_for_target};
use super::tab_strip_projection_lease::TabStripGroupPopupPresentation;
use super::{
    TabStripOverlayState, TabStripProjection, TabStripProjectionLease, TabStripRetainedError,
    TabStripRetainedState, TabStripRootItem, TabStripRouteTable, TabStripTabTarget,
};

mod tab_paths;
use tab_paths::{tab_draggable_for_target, tab_path_for_target, tab_target_for_path};

fn group_rename_presentation_for_target<'a>(
    projection: &'a TabStripProjection,
    target: &super::TabStripGroupTarget,
) -> Option<&'a TabStripGroupPopupPresentation> {
    group_path_for_target(projection, target)
        .and_then(|path| group_for_path(projection, &path))
        .filter(|group| group.capabilities.renamable)
        .and_then(|group| group.popup.as_ref())
        .filter(|popup| popup.rename_placeholder.is_some())
}

fn same_rename_editor(
    old: &TabStripProjection,
    new: &TabStripProjection,
    target: &super::TabStripGroupTarget,
) -> bool {
    let Some(previous) = rename_editor(old, target) else {
        return false;
    };
    rename_editor(new, target) == Some(previous)
}

fn rename_editor<'a>(
    projection: &'a TabStripProjection,
    target: &super::TabStripGroupTarget,
) -> Option<(
    &'a str,
    &'a str,
    super::tab_strip_projection_lease::TabStripRenamePolicy,
)> {
    let path = group_path_for_target(projection, target)?;
    let group = group_for_path(projection, &path)?;
    if !group.capabilities.renamable {
        return None;
    }
    let popup = group.popup.as_ref()?;
    Some((
        &group.label.value,
        &popup.rename_placeholder.as_ref()?.value,
        popup.rename_policy,
    ))
}

impl TabStripRetainedState {
    pub(crate) fn synchronize_lease(
        &mut self,
        lease: TabStripProjectionLease,
    ) -> Result<bool, TabStripRetainedError> {
        let (projection, port) = lease.into_parts();
        let same_correlation = self.projection.correlation == projection.correlation;
        let overlay_tab_target = match &self.overlay {
            TabStripOverlayState::TabMenu { path, .. } => {
                tab_target_for_path(&self.projection, path)
            }
            _ => None,
        };
        let overlay_group_target = match &self.overlay {
            TabStripOverlayState::GroupPopup { path, .. } => {
                group_for_path(&self.projection, path).map(|group| group.target.clone())
            }
            _ => None,
        };
        let refresh_editor = self.refresh_rename_editor(&projection, overlay_group_target.as_ref());
        let invalid_tab_drag = self.drag.as_ref().is_some_and(|drag| {
            !tab_draggable_for_target(&projection, &drag.source).unwrap_or(false)
        });
        if invalid_tab_drag {
            self.suspend_interaction()?;
        }
        self.inline_rename_consumed.retain(|target| {
            same_correlation
                && group_rename_presentation_for_target(&projection, target)
                    .is_some_and(|popup| popup.request_inline_rename)
        });
        if let Some(drag) = &self.group_drag {
            let valid = group_path_for_target(&projection, &drag.source)
                .and_then(|path| group_for_path(&projection, &path))
                .is_some_and(|group| group.capabilities.draggable);
            if !valid {
                self.group_drag = None;
                self.group_drag_release_pending = false;
            }
        }
        self.bind_drag_origin();
        self.pending_rename_changes = self.pending_rename_changes.take().filter(|pending| {
            pending.correlation == projection.correlation
                && same_rename_editor(&self.projection, &projection, &pending.target)
        });
        self.routes = TabStripRouteTable::from_projection(&projection);
        self.active_reveal_pending = projection.scroll_presentation.request_active_reveal;
        self.projection = projection;
        self.port = port;
        self.rebind_pending_rename_start();
        self.rebind_overlay(overlay_tab_target, overlay_group_target, refresh_editor);
        Ok(true)
    }
    fn rebind_pending_rename_start(&mut self) {
        if let Some(mut pending) = self.pending_rename_start.take()
            && let Some(port) = &self.port
            && pending.correlation == self.projection.correlation
            && group_rename_presentation_for_target(&self.projection, &pending.target)
                .is_some_and(|popup| popup.request_inline_rename)
        {
            pending.port = port.clone();
            self.pending_rename_start = Some(pending);
        }
    }
    fn refresh_rename_editor(
        &self,
        projection: &TabStripProjection,
        target: Option<&super::TabStripGroupTarget>,
    ) -> bool {
        let TabStripOverlayState::GroupPopup {
            rename: Some(draft),
            ..
        } = &self.overlay
        else {
            return false;
        };
        draft.batch_submitted
            || self.projection.correlation != projection.correlation
            || !target
                .is_some_and(|target| same_rename_editor(&self.projection, projection, target))
    }
}

#[cfg(test)]
mod tests;
