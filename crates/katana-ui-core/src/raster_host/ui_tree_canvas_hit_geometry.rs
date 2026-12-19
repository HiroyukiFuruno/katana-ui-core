use super::{
    UiCursor, UiNode, UiNodeKind, UiTreeHitRect, UiTreeHostActionHit, UiTreeRenderArea,
    dimension_px,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScrollHitClip {
    Viewport,
    Document,
}

pub(super) fn node_cursor(node: &UiNode) -> UiCursor {
    node.props().common.cursor
}

pub(super) fn duplicate_panel_label(parent: &UiNode, child: &UiNode) -> bool {
    child.kind() == UiNodeKind::Text && child.props().label == parent.props().label
}

pub(super) fn scroll_source_y(node: &UiNode, area: UiTreeRenderArea) -> f32 {
    (node.props().scroll_area.offset_y as f32 + area.scroll_y.max(0.0)).max(0.0)
}

pub(super) fn clip_scroll_hit(
    mut hit: UiTreeHostActionHit,
    viewport_x: usize,
    viewport_y: usize,
    viewport_width: usize,
    viewport_height: usize,
    source_y: f32,
) -> Option<UiTreeHostActionHit> {
    let visible_left = hit.rect.x;
    let visible_right = hit
        .rect
        .x
        .saturating_add(hit.rect.width)
        .min(viewport_width);
    let visible_top = (hit.rect.y as f32).max(source_y);
    let visible_bottom =
        (hit.rect.y.saturating_add(hit.rect.height) as f32).min(source_y + viewport_height as f32);
    if visible_right <= visible_left || visible_bottom <= visible_top {
        return None;
    }
    hit.rect = UiTreeHitRect {
        x: viewport_x.saturating_add(visible_left),
        y: viewport_y.saturating_add((visible_top - source_y).round().max(0.0) as usize),
        width: visible_right.saturating_sub(visible_left),
        height: (visible_bottom - visible_top).round().max(1.0) as usize,
    };
    Some(hit)
}

#[derive(Debug, Clone, Copy)]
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

#[cfg(test)]
#[path = "ui_tree_canvas_hit_geometry/ui_tree_canvas_hit_geometry_tests.rs"]
mod tests;
