use super::ui_tree_canvas_entry::entry_dimensions;

use super::ui_tree_canvas_hit_metrics::child_container_x;

use super::ui_tree_canvas_hit_metrics::{
    INDENT, NODE_GAP, TEXT_HEIGHT, dimension_px, has_absolute_child,
};

use super::ui_tree_canvas_image_metrics::logical_image_height;

use super::ui_tree_canvas_text::{UiTreeTextContext, UiTreeTextRenderer};

use super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

use super::ui_tree_canvas_tree_parts;

use super::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::render_model::{UiNode, UiNodeKind, UiVisualRole};

pub(super) fn can_render_partial_media_frame_stack(node: &UiNode) -> bool {
    node.kind() == UiNodeKind::Stack && has_absolute_child(node)
}

pub(super) fn container_gap(node: &UiNode) -> usize {
    if !matches!(node.kind(), UiNodeKind::Column) {
        return 0;
    }
    dimension_px(&node.props().common.gap)
}

pub(super) fn child_render_area(
    area: UiTreeRenderArea,
    node: &UiNode,
    child_x: usize,
    padding: ContainerPadding,
) -> UiTreeRenderArea {
    let available_width = area
        .width
        .saturating_sub(padding.left)
        .saturating_sub(padding.right);
    let requested_width = dimension_px(&node.props().common.width);
    let width = if requested_width > 0 {
        requested_width.min(available_width)
    } else {
        available_width
    };
    UiTreeRenderArea {
        x: child_x,
        y: area.y,
        width,
        height: area.height,
        scroll_y: area.scroll_y,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ContainerPadding {
    pub(super) left: usize,
    pub(super) right: usize,
    pub(super) top: usize,
    pub(super) bottom: usize,
}

impl ContainerPadding {
    pub(super) fn from_node(node: &UiNode) -> Self {
        Self {
            left: dimension_px(&node.props().common.padding.left),
            right: dimension_px(&node.props().common.padding.right),
            top: dimension_px(&node.props().common.padding.top),
            bottom: dimension_px(&node.props().common.padding.bottom),
        }
    }
}

fn tree_view_height(node: &UiNode) -> usize {
    let label_height = if node.props().label.trim().is_empty() {
        0
    } else {
        ui_tree_canvas_tree_parts::ROW_HEIGHT
    };
    label_height
        .saturating_add(
            node.props()
                .tree
                .nodes
                .len()
                .saturating_mul(ui_tree_canvas_tree_parts::ROW_HEIGHT),
        )
        .saturating_add(NODE_GAP)
}

#[cfg(test)]
#[path = "ui_tree_canvas_scroll_measure/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_scroll_measure/height_children_measured.rs"]
mod height_children_measured;
pub(super) use height_children_measured::{
    can_render_children_incrementally, measured_node_height,
};
