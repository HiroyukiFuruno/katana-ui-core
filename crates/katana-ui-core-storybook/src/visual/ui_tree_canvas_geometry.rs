use super::{
    Canvas, INDENT, TEXT_HEIGHT, TEXT_SIZE, TextRenderer, UiDimension, UiNode, UiNodeKind,
    UiTreeCanvasPalette, UiTreeRenderArea, UiVisualRole,
};

use crate::visual::ui_tree_canvas_image_metrics::logical_image_height;

const HOVER_SURFACE_ALPHA: u8 = 96;

pub(in crate::visual) fn is_outside_vertical_viewport(
    y: usize,
    height: usize,
    area: UiTreeRenderArea,
) -> bool {
    let viewport_top = area.y;
    let viewport_bottom = area.y.saturating_add(area.height);
    let node_bottom = y.saturating_add(height);
    node_bottom <= viewport_top || y >= viewport_bottom
}

pub(super) fn should_draw_container_label(node: &UiNode) -> bool {
    if node.props().label.trim().is_empty() {
        return false;
    }
    !is_layout_container(node)
}

pub(super) fn child_container_x(node: &UiNode, x: usize) -> usize {
    if is_layout_container(node) {
        return x;
    }
    let indent = if node.kind() == UiNodeKind::Card {
        node.props().common.child_indent.map_or(INDENT, usize::from)
    } else {
        INDENT
    };
    x.saturating_add(indent)
}

pub(super) fn is_layout_container(node: &UiNode) -> bool {
    matches!(
        node.kind(),
        UiNodeKind::AlignCenter
            | UiNodeKind::AlignNode
            | UiNodeKind::Column
            | UiNodeKind::Grid
            | UiNodeKind::Row
            | UiNodeKind::Stack
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ContainerPadding {
    pub(super) left: usize,
    right: usize,
    pub(super) top: usize,
    pub(super) bottom: usize,
}

#[cfg(test)]
#[path = "ui_tree_canvas_geometry/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_geometry/child_draw_gap.rs"]
mod child_draw_gap;
pub(super) use child_draw_gap::{
    child_render_area, dimension_px, draw_hover_background, draw_hover_surface, draw_label,
    gap_after_child, remaining_width, stack_frame_height,
};
