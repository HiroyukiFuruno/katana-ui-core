use super::super::ui_tree_canvas_hit_metrics::remaining_width;
use super::super::ui_tree_canvas_scroll_measure::can_render_partial_media_frame_stack;
use super::super::ui_tree_canvas_types::UiTreeRenderArea;
use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiVisualRole};

const HOVER_SURFACE_PARTIAL_CLIP_GUARD: usize = 20;

pub(super) fn partial_node_temp_height(
    node: &UiNode,
    node_height: usize,
    viewport_height: usize,
) -> usize {
    if can_render_partial_node_in_viewport(node) {
        return viewport_height.max(1);
    }
    if node.props().visual_role == UiVisualRole::HoverSurface {
        return node_height
            .saturating_add(HOVER_SURFACE_PARTIAL_CLIP_GUARD)
            .max(1);
    }
    node_height.max(1)
}

pub(super) fn partial_node_inner_scroll_y(node: &UiNode, source_y: f32) -> f32 {
    if can_render_partial_node_in_viewport(node) {
        return source_y;
    }
    0.0
}

pub(super) fn can_render_partial_node_in_viewport(node: &UiNode) -> bool {
    matches!(node.kind(), UiNodeKind::Text | UiNodeKind::ImageSurface)
        || can_render_partial_media_frame_stack(node)
}

pub(super) fn can_render_partial_hover_text_surface(node: &UiNode) -> bool {
    node.kind() == UiNodeKind::Stack
        && node.props().visual_role == UiVisualRole::HoverSurface
        && node.children().len() == 1
        && node
            .children()
            .first()
            .is_some_and(|child| child.kind() == UiNodeKind::Text)
}

pub(super) fn hover_surface_width(node: &UiNode, x: usize, area: UiTreeRenderArea) -> usize {
    match node.props().common.width {
        UiDimension::Px(width) if width > 0 => usize::from(width),
        _ => remaining_width(area, x),
    }
}
