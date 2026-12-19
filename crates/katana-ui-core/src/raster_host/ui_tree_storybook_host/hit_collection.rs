use super::{
    UiNode, UiTreeHostActionHit, UiTreeInteractionTarget, UiTreeNodeHit, UiTreeRenderArea,
    UiTreeStorybookHost,
};

impl UiTreeStorybookHost {
    #[must_use]
    pub fn host_action_hits(
        &self,
        root: &UiNode,
        area: UiTreeRenderArea,
    ) -> Vec<UiTreeHostActionHit> {
        self.renderer.host_action_hit_rects(root, area)
    }

    #[must_use]
    pub fn viewport_host_action_hits(
        &self,
        root: &UiNode,
        area: UiTreeRenderArea,
    ) -> Vec<UiTreeHostActionHit> {
        self.renderer.viewport_host_action_hit_rects(root, area)
    }

    #[must_use]
    pub fn viewport_interaction_hits(
        &self,
        root: &UiNode,
        area: UiTreeRenderArea,
    ) -> (Vec<UiTreeHostActionHit>, Vec<UiTreeNodeHit>) {
        self.renderer.viewport_interaction_hit_rects(root, area)
    }

    #[must_use]
    pub fn interaction_target_at(
        &self,
        root: &UiNode,
        area: UiTreeRenderArea,
        x: f32,
        y: f32,
    ) -> Option<UiTreeInteractionTarget> {
        let (hits, node_hits) = self.viewport_interaction_hits(root, area);
        Self::interaction_target_for_hits_at(&hits, &node_hits, x, y)
    }

    #[must_use]
    pub fn interaction_target_for_hits_at(
        hits: &[UiTreeHostActionHit],
        node_hits: &[UiTreeNodeHit],
        x: f32,
        y: f32,
    ) -> Option<UiTreeInteractionTarget> {
        UiTreeInteractionTarget::from_hits_at(hits, node_hits, x, y)
    }

    #[must_use]
    pub fn document_host_action_hits(
        &self,
        root: &UiNode,
        area: UiTreeRenderArea,
    ) -> Vec<UiTreeHostActionHit> {
        self.renderer.document_host_action_hit_rects(root, area)
    }

    #[must_use]
    pub fn document_node_hits(&self, root: &UiNode, area: UiTreeRenderArea) -> Vec<UiTreeNodeHit> {
        self.renderer.document_node_hit_rects(root, area)
    }

    #[must_use]
    pub fn viewport_node_hits(&self, root: &UiNode, area: UiTreeRenderArea) -> Vec<UiTreeNodeHit> {
        self.renderer.viewport_node_hit_rects(root, area)
    }
}
