use super::{
    TAB_GAP_PX, TabStripDropCandidate, TabStripDropCandidateKind, TabStripLabelInteraction,
    TabStripLabelRenderRequest, TabStripOverlayState, TabStripPaintOperation,
    TabStripRetainedError, TabStripRetainedState, TabStripTabDescriptor,
};

impl TabStripRetainedState {
    pub(super) fn render_tab_label(
        &mut self,
        ui: &mut egui::Ui,
        tab: &TabStripTabDescriptor,
        path: &str,
        x: f32,
        bounds: egui::Rect,
        operations: &mut Vec<TabStripPaintOperation>,
        active_reveal_pending: &mut bool,
    ) -> Result<super::super::TabStripLabelRender, TabStripRetainedError> {
        self.render_label(
            ui,
            operations,
            TabStripLabelRenderRequest {
                text: &tab.label,
                path: format!("{path}-label"),
                x,
                bounds,
                active: tab.capabilities.active,
                active_reveal_pending,
                interaction: TabStripLabelInteraction {
                    route_path: tab.capabilities.selectable.then(|| format!("{path}-label")),
                },
                draggable: tab.capabilities.draggable,
                background_color: None,
                marker_color: self.member_color,
            },
        )
    }

    pub(super) fn update_tab_interaction(
        &mut self,
        ui: &egui::Ui,
        tab: &TabStripTabDescriptor,
        path: &str,
        label: &super::super::TabStripLabelRender,
    ) -> Result<(), TabStripRetainedError> {
        if tab.capabilities.accepts_tab_drop
            || self.projection.drop_policy
                == super::super::tab_strip_projection_lease::TabStripDropPolicy::NearestGhostCenter
        {
            self.drag_candidates.push(TabStripDropCandidate {
                bounds: label.bounds,
                kind: TabStripDropCandidateKind::Tab(tab.target.copy_for_route()),
            });
        }
        if label.drag_started {
            self.start_tab_drag(tab, label.bounds, ui)?;
        }
        if label.drag_stopped
            && self
                .drag
                .as_ref()
                .is_some_and(|drag| drag.source.same_target(&tab.target))
        {
            self.drag_release_pending = true;
        }
        if label.secondary_clicked && tab.context_menu.is_some() {
            self.overlay_input.opened_by_secondary = Some((path.to_owned(), label.bounds));
            self.overlay = TabStripOverlayState::TabMenu {
                path: path.to_owned(),
                anchor: egui::pos2(label.bounds.min.x, label.bounds.max.y + TAB_GAP_PX),
                submenu_path: Vec::new(),
            };
        }
        Ok(())
    }
}
