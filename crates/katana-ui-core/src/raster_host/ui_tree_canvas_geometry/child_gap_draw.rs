use super::{
    Canvas, ContainerPadding, HOVER_SURFACE_ALPHA, TEXT_HEIGHT, UiDimension, UiNode, UiNodeKind,
    UiTreeCanvasPalette, UiTreeRenderArea, UiVisualRole, logical_image_height,
};

pub(in super::super) fn column_gap(node: &UiNode) -> usize {
    if node.kind() == UiNodeKind::Column {
        return dimension_px(&node.props().common.gap);
    }
    0
}

pub(in super::super) fn gap_after_child(
    parent: &UiNode,
    child: &UiNode,
    next_child: &UiNode,
) -> usize {
    if child.kind() == UiNodeKind::ScrollArea && next_child.kind() == UiNodeKind::ScrollArea {
        return 0;
    }
    column_gap(parent)
}

pub(in super::super) fn draw_hover_surface(
    canvas: &mut Canvas,
    node: &UiNode,
    x: usize,
    y: usize,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
    height: usize,
) {
    if node.props().visual_role == UiVisualRole::HoverSurface {
        let requested_width = dimension_px(&node.props().common.width);
        let width = if requested_width > 0 {
            requested_width
        } else {
            area.width.saturating_sub(x.saturating_sub(area.x))
        };
        let child = node.children().first();
        let hover_height = child.map_or(0, |child| usize::from(child.hover_paint_height));
        let left = child
            .filter(|_| hover_height > 0)
            .map_or(0, |child| dimension_px(&child.props().common.margin.left));
        canvas.blend_rect(
            x.saturating_add(left),
            y,
            width.saturating_sub(left),
            height.max(TEXT_HEIGHT).max(hover_height),
            palette.hover_background,
            HOVER_SURFACE_ALPHA,
        );
    }
}

pub(in super::super) fn draw_hover_background(
    canvas: &mut Canvas,
    node: &UiNode,
    x: usize,
    y: usize,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
) {
    if !node.props().interaction.hovered || node.props().disabled {
        return;
    }
    if !matches!(node.kind(), UiNodeKind::Text | UiNodeKind::Accordion) {
        return;
    }
    let requested_width = dimension_px(&node.props().common.width);
    let width = if requested_width > 0 {
        requested_width
    } else {
        remaining_width(area, x)
    };
    canvas.fill_rect(
        x,
        y,
        width,
        dimension_px(&node.props().common.height).max(TEXT_HEIGHT),
        palette.hover_background,
    );
}

pub(in super::super) fn remaining_width(area: UiTreeRenderArea, x: usize) -> usize {
    area.width.saturating_sub(x.saturating_sub(area.x)).max(1)
}

pub(in super::super) fn stack_frame_height(node: &UiNode) -> usize {
    let own_height = dimension_px(&node.props().common.height);
    if own_height > 0 {
        return own_height;
    }
    node.children()
        .first()
        .map(child_media_height)
        .unwrap_or(TEXT_HEIGHT)
}

pub(in super::super) fn child_media_height(node: &UiNode) -> usize {
    let requested = dimension_px(&node.props().common.height);
    if requested > 0 {
        return requested;
    }
    if node.kind() == UiNodeKind::ImageSurface {
        let image = &node.props().image_surface;
        return logical_image_height(image);
    }
    TEXT_HEIGHT
}

pub(in super::super) fn is_layout_container(node: &UiNode) -> bool {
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

impl ContainerPadding {
    pub(in super::super) fn from_node(node: &UiNode) -> Self {
        Self {
            left: dimension_px(&node.props().common.padding.left),
            right: dimension_px(&node.props().common.padding.right),
            top: dimension_px(&node.props().common.padding.top),
            bottom: dimension_px(&node.props().common.padding.bottom),
        }
    }
}

pub(in super::super) fn child_render_area(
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

pub(in super::super) fn dimension_px(value: &UiDimension) -> usize {
    match value {
        UiDimension::Px(value) => usize::from(*value),
        _ => 0,
    }
}
