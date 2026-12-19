use super::{
    CloseableTabStrip, CloseableTabStripAdapter, SanitizedTabProjection,
    SanitizedTabProjectionAdapter, SanitizedTabProjectionBoundaryFacts,
    SanitizedTabProjectionClosedEvent, SanitizedTabProjectionFrame,
    SanitizedTabProjectionRouteTable, append_group,
};

impl SanitizedTabProjectionAdapter {
    pub(crate) fn from_projection(projection: Option<&SanitizedTabProjection>) -> Self {
        let (strip, routes) = projection.map_or_else(empty_projection_state, projection_to_state);
        Self { strip, routes }
    }

    pub(crate) fn replace_projection(&mut self, projection: Option<&SanitizedTabProjection>) {
        let (strip, routes) = projection.map_or_else(empty_projection_state, projection_to_state);
        self.strip = strip;
        self.routes = routes;
    }

    pub(crate) fn show(&mut self, ui: &mut egui::Ui) -> SanitizedTabProjectionFrame {
        let rendered = CloseableTabStripAdapter.show(ui, &mut self.strip);
        let closed_events = rendered
            .events()
            .iter()
            .filter_map(|event| self.routes.route_event(event))
            .collect();
        SanitizedTabProjectionFrame {
            widget_rect: rendered.widget_rect(),
            tab_rects: rendered.tab_rects().iter().map(|(_, rect)| *rect).collect(),
            group_rects: rendered
                .group_rects()
                .iter()
                .map(|(_, rect)| *rect)
                .collect(),
            closed_events,
            #[cfg(test)]
            structural_tab_rects: rendered.tab_rects().to_vec(),
            #[cfg(test)]
            structural_close_rects: rendered.close_rects().to_vec(),
            #[cfg(test)]
            raw_events: rendered.events().to_vec(),
        }
    }

    #[cfg(test)]
    pub(crate) fn active_tab_id(&self) -> Option<&str> {
        self.strip
            .state()
            .active_tab_id
            .as_ref()
            .map(|id| id.as_str())
    }
}

impl SanitizedTabProjectionFrame {
    pub(crate) fn into_closed_events(self) -> Vec<SanitizedTabProjectionClosedEvent> {
        self.closed_events
    }

    pub(crate) fn boundary_facts(&self) -> SanitizedTabProjectionBoundaryFacts<'_> {
        SanitizedTabProjectionBoundaryFacts {
            widget_rect: self.widget_rect,
            rendered_tab_rects: &self.tab_rects,
            rendered_group_rects: &self.group_rects,
            #[cfg(test)]
            tab_rects: &self.structural_tab_rects,
            #[cfg(test)]
            close_rects: &self.structural_close_rects,
            closed_event_count: self.closed_events.len(),
            #[cfg(test)]
            events: &self.raw_events,
        }
    }

    pub(crate) fn has_render_facts(&self) -> bool {
        let facts = self.boundary_facts();
        facts.widget_rect.width() > 0.0
            && facts.widget_rect.height() > 0.0
            && facts
                .rendered_tab_rects
                .iter()
                .all(|rect| rect.width() > 0.0)
            && facts
                .rendered_group_rects
                .iter()
                .all(|rect| rect.height() > 0.0)
            && facts.closed_event_count
                <= facts.rendered_tab_rects.len() + facts.rendered_group_rects.len()
    }
}

pub(super) fn empty_projection_state() -> (CloseableTabStrip, SanitizedTabProjectionRouteTable) {
    (
        CloseableTabStrip::new("sanitized-tab-strip").stable_state_id("sanitized-tab-strip"),
        SanitizedTabProjectionRouteTable::default(),
    )
}

pub(super) fn projection_to_state(
    projection: &SanitizedTabProjection,
) -> (CloseableTabStrip, SanitizedTabProjectionRouteTable) {
    let mut strip = CloseableTabStrip::new("sanitized-tab-strip");
    let mut active_id = None;
    let mut path = Vec::new();
    let mut routes = SanitizedTabProjectionRouteTable::default();
    let mut groups = projection.groups.iter().enumerate().collect::<Vec<_>>();
    groups.sort_by_key(|(index, group)| (group.order, *index));
    for (index, group) in groups {
        path.push(index);
        append_group(group, &path, None, &mut strip, &mut active_id, &mut routes);
        path.pop();
    }
    if let Some(active_id) = active_id {
        strip = strip.active_tab_id(active_id);
    }
    (strip.stable_state_id("sanitized-tab-strip"), routes)
}

#[cfg(test)]
pub(super) fn projection_to_strip(projection: &SanitizedTabProjection) -> CloseableTabStrip {
    projection_to_state(projection).0
}

pub(super) fn structural_id(kind: &str, path: &[usize]) -> String {
    let suffix = path
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join("-");
    format!("sanitized-{kind}-{suffix}")
}
