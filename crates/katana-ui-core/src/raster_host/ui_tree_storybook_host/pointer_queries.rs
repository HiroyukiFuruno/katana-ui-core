use super::{
    UiCursor, UiNode, UiNodeId, UiTreeHostActionHit, UiTreeHostActionHitQuery, UiTreeRenderArea,
    UiTreeStorybookHost,
};

impl UiTreeStorybookHost {
    #[must_use]
    pub fn host_action_hit_at(
        &self,
        root: &UiNode,
        area: UiTreeRenderArea,
        x: f32,
        y: f32,
    ) -> Option<UiTreeHostActionHit> {
        self.host_action_hits_at(root, area, x, y)
            .into_iter()
            .next()
    }

    #[must_use]
    pub fn host_action_hits_at(
        &self,
        root: &UiNode,
        area: UiTreeRenderArea,
        x: f32,
        y: f32,
    ) -> Vec<UiTreeHostActionHit> {
        let hits = self.host_action_hits(root, area);
        Self::filter_host_action_hits_at(&hits, x, y)
    }

    #[must_use]
    pub fn filter_host_action_hits_at(
        hits: &[UiTreeHostActionHit],
        x: f32,
        y: f32,
    ) -> Vec<UiTreeHostActionHit> {
        UiTreeHostActionHitQuery::new(hits)
            .cloned_hits_at(x, y)
            .collect()
    }

    #[must_use]
    pub fn cursor_for_host_action_hits_at(
        hits: &[UiTreeHostActionHit],
        x: f32,
        y: f32,
    ) -> UiCursor {
        Self::filter_host_action_hits_at(hits, x, y)
            .into_iter()
            .find_map(|hit| (hit.cursor != UiCursor::Default).then_some(hit.cursor))
            .unwrap_or(UiCursor::Default)
    }

    #[must_use]
    pub fn hovered_action_node_id_for_host_action_hits_at(
        hits: &[UiTreeHostActionHit],
        x: f32,
        y: f32,
    ) -> Option<UiNodeId> {
        Self::filter_host_action_hits_at(hits, x, y)
            .into_iter()
            .next()
            .map(|hit| hit.action.target)
    }

    #[must_use]
    pub fn cursor_at(&self, root: &UiNode, area: UiTreeRenderArea, x: f32, y: f32) -> UiCursor {
        let hits = self.host_action_hits(root, area);
        Self::cursor_for_host_action_hits_at(&hits, x, y)
    }

    #[must_use]
    pub fn hovered_action_node_id_at(
        &self,
        root: &UiNode,
        area: UiTreeRenderArea,
        x: f32,
        y: f32,
    ) -> Option<UiNodeId> {
        let hits = self.host_action_hits(root, area);
        Self::hovered_action_node_id_for_host_action_hits_at(&hits, x, y)
    }
}
