use super::ui_tree_canvas_types::UiTreeRenderArea;

use crate::raster_host::ui_tree_canvas_image_metrics::logical_image_height;

use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiPosition, UiVisualRole};

pub(super) const TEXT_HEIGHT: usize = 20;

pub(super) const NODE_GAP: usize = 8;

pub(super) const INDENT: usize = 16;

pub(super) const BUTTON_DRAW_WIDTH: usize = 96;

pub(super) const BUTTON_SLOT_WIDTH: usize = 104;

pub(super) const TOGGLE_TRACK_WIDTH: usize = 48;

pub(super) const TOGGLE_TRACK_HEIGHT: usize = 22;

const CHECKBOX_SLOT_WIDTH: usize = 28;

const DEFAULT_SLOT_WIDTH: usize = 104;

const TEXT_ADVANCE: usize = 10;

const TEXT_SLOT_PADDING: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct AbsoluteChildRect {
    pub x: usize,
    pub y: usize,
}

pub(super) fn has_absolute_child(node: &UiNode) -> bool {
    node.children().iter().any(is_absolute)
}

pub(super) fn is_absolute(node: &UiNode) -> bool {
    node.props().common.position == UiPosition::Absolute
}

pub(super) fn should_draw_container_label(node: &UiNode) -> bool {
    !node.props().label.trim().is_empty() && !is_layout_container(node)
}

pub(super) fn button_dimensions(node: &UiNode) -> (usize, usize) {
    let requested_width = dimension_px(&node.props().common.width);
    let requested_height = dimension_px(&node.props().common.height);
    (
        if requested_width > 0 {
            requested_width
        } else {
            BUTTON_DRAW_WIDTH
        },
        if requested_height > 0 {
            requested_height
        } else {
            TEXT_HEIGHT
        },
    )
}

pub(super) const fn toggle_dimensions() -> (usize, usize) {
    (TOGGLE_TRACK_WIDTH, TOGGLE_TRACK_HEIGHT)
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

pub(super) fn row_indent(node: &UiNode) -> usize {
    dimension_px(&node.props().common.margin.left)
}

pub(super) fn remaining_width(area: UiTreeRenderArea, x: usize) -> usize {
    area.width.saturating_sub(x.saturating_sub(area.x)).max(1)
}

pub(super) fn dimension_px(value: &UiDimension) -> usize {
    match value {
        UiDimension::Px(value) => usize::from(*value),
        _ => 0,
    }
}

pub(super) fn render_origin_y(root: &UiNode, area: UiTreeRenderArea) -> usize {
    if root.kind() == UiNodeKind::ScrollArea {
        return area.y;
    }
    area.y
        .saturating_sub(area.scroll_y.round().max(0.0) as usize)
}

fn is_layout_container(node: &UiNode) -> bool {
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

#[cfg(test)]
#[path = "ui_tree_canvas_hit_metrics/ui_tree_canvas_hit_metrics_tests.rs"]
mod tests;

#[path = "ui_tree_canvas_hit_metrics/height_width_control.rs"]
mod height_width_control;
pub(super) use height_width_control::{absolute_child_rect, frame_height, slot_width};
#[cfg(test)]
pub(super) use height_width_control::{
    button_slot_width, child_height, control_row_height, control_row_width,
};
