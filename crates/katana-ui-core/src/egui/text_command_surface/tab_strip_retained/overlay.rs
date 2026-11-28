use super::support::{group_for_path, rect_from_ui_rect, tab_menu_for_path, ui_rect, union_bounds};
use super::{
    TabStripOverlayState, TabStripPaintPlan, TabStripProjection, TabStripRetainedError,
    TabStripRetainedState,
};

struct OverlayContent<'a> {
    path: String,
    anchor: egui::Pos2,
    submenu_path: Vec<usize>,
    entries: &'a [super::TabStripMenuEntry],
    route_prefix: String,
    rename: Option<Box<super::TabStripRenameDraft>>,
    prefix: Option<super::support::TabStripGroupPopupPrefix>,
}

impl TabStripRetainedState {
    pub(super) fn render_overlay(
        &mut self,
        ui: &mut egui::Ui,
        projection: &TabStripProjection,
    ) -> Result<Option<TabStripPaintPlan>, TabStripRetainedError> {
        let state = std::mem::replace(&mut self.overlay, TabStripOverlayState::Closed);
        let Some(OverlayContent {
            path,
            anchor,
            submenu_path,
            entries,
            route_prefix,
            rename,
            prefix,
        }) = self.prepare_overlay(ui, projection, state)?
        else {
            return Ok(None);
        };
        let protected_bounds = prefix
            .as_ref()
            .map(|value| vec![value.bounds])
            .unwrap_or_default();
        let mut outcome = self.render_overlay_tree(
            ui,
            entries,
            &route_prefix,
            anchor,
            submenu_path,
            &protected_bounds,
        )?;
        let retained_anchor = merge_prefix(prefix, anchor, &mut outcome)?;
        self.retain_overlay_result(
            projection,
            path,
            anchor,
            retained_anchor,
            rename,
            &mut outcome,
        );
        Ok(Some(outcome.paint_plan))
    }
    fn prepare_overlay<'a>(
        &mut self,
        ui: &mut egui::Ui,
        projection: &'a TabStripProjection,
        state: TabStripOverlayState,
    ) -> Result<Option<OverlayContent<'a>>, TabStripRetainedError> {
        let before = state.clone();
        match state {
            TabStripOverlayState::Closed => Ok(None),
            TabStripOverlayState::TabMenu {
                path,
                anchor,
                submenu_path,
            } => {
                let Some(menu) = tab_menu_for_path(projection, &path) else {
                    return Ok(None);
                };
                Ok(Some(OverlayContent {
                    route_prefix: format!("{path}-menu"),
                    path,
                    anchor,
                    submenu_path,
                    entries: &menu.entries,
                    rename: None,
                    prefix: None,
                }))
            }
            TabStripOverlayState::GroupPopup {
                path,
                anchor,
                submenu_path,
                rename,
            } => self.prepare_group_overlay(
                ui,
                projection,
                path,
                anchor,
                submenu_path,
                rename,
                before,
            ),
        }
    }
    fn prepare_group_overlay<'a>(
        &mut self,
        ui: &mut egui::Ui,
        projection: &'a TabStripProjection,
        path: String,
        anchor: egui::Pos2,
        submenu_path: Vec<usize>,
        rename: Option<Box<super::TabStripRenameDraft>>,
        before: TabStripOverlayState,
    ) -> Result<Option<OverlayContent<'a>>, TabStripRetainedError> {
        let Some(group) = group_for_path(projection, &path) else {
            return Ok(None);
        };
        let Some(popup) = group.popup.as_ref() else {
            return Ok(None);
        };
        let mut rendered = self.render_group_popup_prefix(ui, &path, anchor, group, rename)?;
        if let Some(pending) = self.pending_rename_changes.as_mut() {
            pending.before = Some(before);
        }
        if rendered.closed {
            return Ok(None);
        }
        Ok(Some(OverlayContent {
            route_prefix: format!("{path}-popup"),
            path,
            anchor: rendered.content_anchor,
            submenu_path,
            entries: &popup.entries,
            rename: rendered.rename.take(),
            prefix: Some(rendered),
        }))
    }
    fn retain_overlay_result(
        &mut self,
        projection: &TabStripProjection,
        path: String,
        anchor: egui::Pos2,
        retained_anchor: egui::Pos2,
        rename: Option<Box<super::TabStripRenameDraft>>,
        outcome: &mut super::support::TabStripOverlayOutcome,
    ) {
        let submenu_path = std::mem::take(&mut outcome.submenu_path);
        self.overlay = if outcome.closed {
            TabStripOverlayState::Closed
        } else if rename.is_some() {
            TabStripOverlayState::GroupPopup {
                path,
                anchor: retained_anchor,
                submenu_path,
                rename,
            }
        } else if group_for_path(projection, &path).is_some() {
            TabStripOverlayState::GroupPopup {
                path,
                anchor: retained_anchor,
                submenu_path,
                rename: None,
            }
        } else {
            TabStripOverlayState::TabMenu {
                path,
                anchor,
                submenu_path,
            }
        };
    }
}

fn merge_prefix(
    prefix: Option<super::support::TabStripGroupPopupPrefix>,
    anchor: egui::Pos2,
    outcome: &mut super::support::TabStripOverlayOutcome,
) -> Result<egui::Pos2, TabStripRetainedError> {
    let retained_anchor = prefix.as_ref().map_or(anchor, |value| value.bounds.min);
    if let Some(prefix) = prefix {
        let mut operations = prefix.operations;
        operations.append(&mut outcome.paint_plan.operations);
        outcome.paint_plan.operations = operations;
        outcome.paint_plan.surface_bounds = ui_rect(
            union_bounds(&[
                prefix.bounds,
                rect_from_ui_rect(outcome.paint_plan.surface_bounds),
            ])
            .ok_or(TabStripRetainedError::MissingOverlayBounds)?,
        );
    }
    Ok(retained_anchor)
}

#[cfg(test)]
#[path = "overlay_tests.rs"]
mod tests;
