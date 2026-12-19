use super::{UiDimension, UiNode, UiNodeId, UiNodeKind, UiVisualRole};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiTree {
    root: UiNode,
}

impl UiTree {
    #[must_use]
    pub fn new(root: impl Into<UiNode>) -> Self {
        Self { root: root.into() }
    }

    #[must_use]
    pub fn root(&self) -> &UiNode {
        &self.root
    }

    #[must_use]
    pub fn with_hovered_node_id(&self, hovered_node_id: Option<&UiNodeId>) -> Self {
        let Some(hovered_node_id) = hovered_node_id else {
            return self.clone();
        };
        Self {
            root: hovered_node(self.root.clone(), hovered_node_id),
        }
    }

    #[must_use]
    pub fn with_hover_surface_for_node_id(&self, hovered_node_id: Option<&UiNodeId>) -> Self {
        let Some(hovered_node_id) = hovered_node_id else {
            return self.clone();
        };
        Self {
            root: hover_surface_node(self.root.clone(), hovered_node_id),
        }
    }

    #[must_use]
    pub fn with_animation_phase(&self, phase: u16) -> Self {
        Self {
            root: animation_phase_node(self.root.clone(), phase),
        }
    }

    #[must_use]
    pub fn with_scroll_area_offset_y(&self, offset_y: u32) -> Self {
        Self {
            root: scroll_area_offset_y_node(self.root.clone(), offset_y),
        }
    }
}

fn hovered_node(mut node: UiNode, hovered_node_id: &UiNodeId) -> UiNode {
    node.props.interaction.hovered = node.id() == hovered_node_id;
    node.children = node
        .children
        .into_iter()
        .map(|child| hovered_node(child, hovered_node_id))
        .collect();
    node
}

fn hover_surface_node(mut node: UiNode, hovered_node_id: &UiNodeId) -> UiNode {
    if node_matches_hover_surface(&node, hovered_node_id) {
        let mut surface = UiNode::new(UiNodeKind::Stack, "");
        surface.props.common = node.props.common.clone();
        if node.kind() == UiNodeKind::Text {
            surface.props.common.height = UiDimension::Auto;
            surface.props.common.padding = Default::default();
        }
        surface.props.visual_role = UiVisualRole::HoverSurface;
        surface.hover_surface_tracks_hit = true;
        surface.children.push(node);
        return surface;
    }
    node.children = node
        .children
        .into_iter()
        .map(|child| hover_surface_node(child, hovered_node_id))
        .collect();
    node
}

fn node_matches_hover_surface(node: &UiNode, hovered_node_id: &UiNodeId) -> bool {
    if node.id() == hovered_node_id {
        return true;
    }
    let semantic_node_id = node.props.common.semantic_node_id.trim();
    !semantic_node_id.is_empty() && semantic_node_id == hovered_node_id.as_str()
}

fn animation_phase_node(mut node: UiNode, phase: u16) -> UiNode {
    node.props.interaction.animation_phase = phase;
    node.children = node
        .children
        .into_iter()
        .map(|child| animation_phase_node(child, phase))
        .collect();
    node
}

fn scroll_area_offset_y_node(mut node: UiNode, offset_y: u32) -> UiNode {
    if node.kind() == UiNodeKind::ScrollArea {
        node.props.scroll_area.offset_y = offset_y;
    }
    node.children = node
        .children
        .into_iter()
        .map(|child| scroll_area_offset_y_node(child, offset_y))
        .collect();
    node
}

#[cfg(all(test, feature = "raster-host"))]
#[path = "tree_model_hover_surface_tests.rs"]
mod hover_surface_tests;

#[cfg(test)]
#[path = "tree_model/tests.rs"]
mod tests;
