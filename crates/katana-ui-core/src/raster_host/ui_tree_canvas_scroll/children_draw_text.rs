use super::{
    ContainerPadding, ScrollDrawContext, UiNode, UiNodeKind, UiTreeCanvasRenderer,
    UiTreeRenderArea, UiTreeTextContext, UiTreeTextMetrics, UiVisualRole, child_container_x,
    child_render_area, container_gap, dimension_px, draw_visible_node,
};

pub(super) fn draw_clipped_incremental_children(
    context: &mut ScrollDrawContext<'_, '_>,
    node: &UiNode,
    x: usize,
    logical_y: &mut f32,
    render_y: &mut f32,
    node_top: f32,
    requested_height: usize,
) {
    let child_logical_top = *logical_y;
    let child_render_top = *render_y;
    let renderer = context.renderer;
    let source_y = context.source_y;
    let child_area = context.area;
    let palette = context.palette;
    let text_context = context.text_context;
    context.canvas.with_clip_at_logical_y(
        x,
        child_render_top,
        child_area
            .width
            .saturating_sub(x.saturating_sub(child_area.x)),
        requested_height as f32,
        &mut |canvas| {
            let mut clipped = ScrollDrawContext {
                renderer,
                canvas,
                source_y,
                area: child_area,
                palette,
                text_context,
            };
            draw_visible_children(&mut clipped, node, x, logical_y, render_y);
        },
    );
    let requested_bottom = node_top + requested_height as f32;
    *render_y += requested_bottom - *logical_y;
    *logical_y = requested_bottom;
    debug_assert!(*logical_y >= child_logical_top);
}

pub(in crate::raster_host) fn auto_hover_text_child(node: &UiNode) -> Option<&UiNode> {
    if node.kind() != UiNodeKind::Stack
        || node.props().visual_role != UiVisualRole::HoverSurface
        || dimension_px(&node.props().common.height) > 0
        || node.children().len() != 1
    {
        return None;
    }
    let child = node.children().first()?;
    (child.kind() == UiNodeKind::Text).then_some(child)
}

pub(super) fn logical_text_height(
    renderer: &UiTreeCanvasRenderer,
    context: UiTreeTextContext<'_>,
    node: &UiNode,
    x: usize,
    area: UiTreeRenderArea,
) -> f32 {
    let requested = dimension_px(&node.props().common.height);
    if requested > 0 {
        return requested as f32;
    }
    let measured = renderer.measured_scroll_node_height(node, context, x, area) as f32;
    let metrics = UiTreeTextMetrics::for_node_with_typography(node, context.typography);
    if metrics.line_box_height.fract() == 0.0 {
        return measured;
    }
    let line_count = (measured / metrics.line_box_height).round().max(1.0);
    line_count * metrics.line_box_height
}

pub(super) fn draw_visible_children(
    context: &mut ScrollDrawContext<'_, '_>,
    node: &UiNode,
    x: usize,
    logical_y: &mut f32,
    render_y: &mut f32,
) {
    let source_y = context.source_y;
    let area = context.area;
    let padding = ContainerPadding::from_node(node);
    *logical_y += padding.top as f32;
    *render_y += padding.top as f32;
    let child_x = child_container_x(node, x).saturating_add(padding.left);
    let child_area = child_render_area(area, node, child_x, padding);
    let gap = container_gap(node);
    for (index, child) in node.children().iter().enumerate() {
        if index > 0 {
            *logical_y += gap as f32;
            *render_y += gap as f32;
        }
        if *logical_y >= source_y + area.height as f32 {
            break;
        }
        let parent_area = context.area;
        context.area = child_area;
        draw_visible_node(context, child, child_x, logical_y, render_y);
        context.area = parent_area;
    }
    *logical_y += padding.bottom as f32;
    *render_y += padding.bottom as f32;
}
