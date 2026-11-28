use crate::text_surface::{
    TextSurfaceAccessibilityNode, TextSurfaceAccessibilityTarget, TextSurfaceAccessibilityTree,
};

pub(super) struct AuxiliaryNode<'a> {
    pub(super) id: egui::Id,
    pub(super) source: &'a TextSurfaceAccessibilityNode,
}

pub(super) fn accessibility_nodes(
    root_id: egui::Id,
    tree: &TextSurfaceAccessibilityTree,
) -> Vec<AuxiliaryNode<'_>> {
    tree.gutter_targets
        .iter()
        .chain(tree.context_target.iter())
        .map(|source| AuxiliaryNode {
            id: root_id.with(accessibility_target_key(&source.target)),
            source,
        })
        .collect()
}

pub(super) fn accessibility_target_key(target: &TextSurfaceAccessibilityTarget) -> String {
    match target {
        TextSurfaceAccessibilityTarget::Surface => "surface".to_string(),
        TextSurfaceAccessibilityTarget::GutterRow { logical_row } => {
            format!("gutter-row:{logical_row}")
        }
        TextSurfaceAccessibilityTarget::GutterMarker {
            logical_row,
            marker_id,
        } => format!("gutter-marker:{logical_row}:{marker_id}"),
        TextSurfaceAccessibilityTarget::ContextSelection => "context-selection".to_string(),
    }
}
