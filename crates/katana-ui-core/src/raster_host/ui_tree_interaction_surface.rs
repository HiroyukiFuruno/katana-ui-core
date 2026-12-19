use super::ui_tree_canvas::UiTreeCanvasRenderer;
use super::ui_tree_canvas_types::{
    UiTreeHostActionHit, UiTreeHostActionHitQuery, UiTreeInteractionTarget, UiTreeNodeHit,
    UiTreeRenderArea,
};
use katana_ui_core::render_model::{UiCursor, UiNode, UiNodeId};
use katana_ui_core::theme::ThemeSnapshot;

#[derive(Debug, Clone)]
pub struct UiTreeInteractionSurface {
    hits: Vec<UiTreeHostActionHit>,
    node_hits: Vec<UiTreeNodeHit>,
}

impl UiTreeInteractionSurface {
    #[must_use]
    pub fn from_rendered_tree(root: &UiNode, area: UiTreeRenderArea, theme: ThemeSnapshot) -> Self {
        let renderer = UiTreeCanvasRenderer::new(theme);
        let (hits, node_hits) = renderer.viewport_interaction_hit_rects(root, area);
        Self::from_interaction_hits(hits, node_hits)
    }

    #[must_use]
    pub fn from_hits(hits: Vec<UiTreeHostActionHit>) -> Self {
        Self::from_interaction_hits(hits, Vec::new())
    }

    #[must_use]
    pub fn from_interaction_hits(
        hits: Vec<UiTreeHostActionHit>,
        node_hits: Vec<UiTreeNodeHit>,
    ) -> Self {
        Self { hits, node_hits }
    }

    #[must_use]
    pub fn hits(&self) -> &[UiTreeHostActionHit] {
        &self.hits
    }

    #[must_use]
    pub fn node_hits(&self) -> &[UiTreeNodeHit] {
        &self.node_hits
    }

    pub fn hits_at(&self, x: f32, y: f32) -> impl Iterator<Item = &UiTreeHostActionHit> {
        UiTreeHostActionHitQuery::new(&self.hits).hits_at(x, y)
    }

    pub fn cloned_hits_at(&self, x: f32, y: f32) -> impl Iterator<Item = UiTreeHostActionHit> + '_ {
        self.hits_at(x, y).cloned()
    }

    #[must_use]
    pub fn target_at(&self, x: f32, y: f32) -> Option<UiTreeInteractionTarget> {
        UiTreeInteractionTarget::from_hits_at(&self.hits, &self.node_hits, x, y)
    }

    #[must_use]
    pub fn cursor_at(&self, x: f32, y: f32) -> UiCursor {
        self.target_at(x, y)
            .and_then(|target| (target.cursor != UiCursor::Default).then_some(target.cursor))
            .unwrap_or(UiCursor::Default)
    }

    #[must_use]
    pub fn hovered_action_node_id_at(&self, x: f32, y: f32) -> Option<UiNodeId> {
        self.hits_at(x, y)
            .next()
            .map(|hit| hit.action.target.clone())
    }

    #[must_use]
    pub fn hovered_node_id_at(&self, x: f32, y: f32) -> Option<UiNodeId> {
        self.target_at(x, y).map(|target| target.hover_node_id())
    }
}

#[cfg(test)]
#[path = "ui_tree_interaction_surface/tests.rs"]
mod tests;
