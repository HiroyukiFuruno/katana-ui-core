#[path = "ui_tree_canvas_hit_clip.rs"]
mod clip;
use clip::{
    clip_action_hits_to_viewport, clip_node_hits_to_viewport,
};

fn semantic_node_id(node: &UiNode) -> Option<UiNodeId> {
    let value = node.props().common.semantic_node_id.trim();
    if value.is_empty() {
        return None;
    }
    Some(value.to_string().into())
}
