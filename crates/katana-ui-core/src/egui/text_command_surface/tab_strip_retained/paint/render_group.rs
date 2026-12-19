use super::{
    TabStripDropCandidate, TabStripDropCandidateKind, TabStripGroupDescriptor,
    TabStripLabelInteraction, TabStripLabelRenderRequest, TabStripPaintOperation,
    TabStripRetainedError, TabStripRetainedState, TabStripTabDescriptor, TabStripTrailingControl,
};

impl TabStripRetainedState {
    pub(in super::super) fn render_group(
        &mut self,
        ui: &mut egui::Ui,
        group: &TabStripGroupDescriptor,
        path: String,
        x: &mut f32,
        bounds: egui::Rect,
        operations: &mut Vec<TabStripPaintOperation>,
        active_reveal_pending: &mut bool,
    ) -> Result<(), TabStripRetainedError> {
        let label = self.render_group_header(
            ui,
            group,
            &path,
            *x,
            bounds,
            operations,
            active_reveal_pending,
        )?;
        self.update_group_drag(ui, group, &label)?;
        self.project_inline_group_rename(group, &path, label.bounds)?;
        if group.capabilities.accepts_tab_drop {
            self.drag_candidates.push(TabStripDropCandidate {
                bounds: label.bounds,
                kind: TabStripDropCandidateKind::Group(group.target.copy_for_route()),
            });
        }
        self.open_group_secondary_popup(group, &path, &label);
        *x += label.advance;
        if !group.capabilities.collapsed {
            let previous_member_color = self.member_color;
            self.member_color = group.color_presentation.map(|color| color.member);
            let rendered = group.tabs.iter().enumerate().try_for_each(|(index, tab)| {
                self.render_tab(
                    ui,
                    tab,
                    format!("{path}-tab-{index}"),
                    x,
                    bounds,
                    operations,
                    active_reveal_pending,
                )
            });
            self.member_color = previous_member_color;
            rendered?;
            for (index, child) in group.groups.iter().enumerate() {
                self.render_group(
                    ui,
                    child,
                    format!("{path}-group-{index}"),
                    x,
                    bounds,
                    operations,
                    active_reveal_pending,
                )?;
            }
        }
        Ok(())
    }

    pub(super) fn render_group_header(
        &mut self,
        ui: &mut egui::Ui,
        group: &TabStripGroupDescriptor,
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
                text: &group.label,
                path: format!("{path}-header"),
                x,
                bounds,
                active: group.capabilities.collapsed,
                active_reveal_pending,
                interaction: TabStripLabelInteraction {
                    route_path: group
                        .capabilities
                        .collapsible
                        .then(|| format!("{path}-header")),
                },
                draggable: group.capabilities.draggable,
                background_color: group.color_presentation.map(|color| {
                    if group.capabilities.collapsed {
                        color.collapsed_background
                    } else {
                        color.background
                    }
                }),
                marker_color: group.color_presentation.map(|color| color.marker),
            },
        )
    }

    pub(in super::super) fn render_tab(
        &mut self,
        ui: &mut egui::Ui,
        tab: &TabStripTabDescriptor,
        path: String,
        x: &mut f32,
        bounds: egui::Rect,
        operations: &mut Vec<TabStripPaintOperation>,
        active_reveal_pending: &mut bool,
    ) -> Result<(), TabStripRetainedError> {
        let label = self.render_tab_label(
            ui,
            tab,
            &path,
            *x,
            bounds,
            operations,
            active_reveal_pending,
        )?;
        self.update_tab_interaction(ui, tab, &path, &label)?;
        *x += label.advance;
        if (tab.capabilities.closeable || tab.capabilities.pinned)
            && let Some(presentation) = tab.trailing_control.as_ref()
        {
            self.render_tab_trailing_control(
                ui,
                TabStripTrailingControl {
                    tab,
                    presentation,
                    path: format!("{path}-trailing"),
                },
                x,
                bounds,
                operations,
            )?;
        }
        Ok(())
    }
}
