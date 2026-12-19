use super::{
    Canvas, ScrollDrawContext, UiNode, UiScrollAreaProps, UiTreeCanvasPalette,
    UiTreeCanvasRenderer, UiTreeRenderArea, UiTreeTextContext, UiTreeTextMetrics,
    auto_hover_text_child, can_render_children_incrementally, dimension_px,
    draw_clipped_incremental_children, draw_visible_children, leaf, logical_text_height,
};

pub(in super::super) fn draw_scroll_area(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    node: &UiNode,
    x: usize,
    y: &mut usize,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
) {
    let scroll_area = &node.props().scroll_area;
    let viewport = scroll_viewport(scroll_area, x, *y, area);
    let scroll_y = scroll_area.offset_y as f32 + area.scroll_y.max(0.0);
    draw_offset_scroll_area(renderer, canvas, node, viewport, palette, scroll_y);
    *y = y.saturating_add(viewport.height);
}

pub(super) fn scroll_viewport(
    scroll_area: &UiScrollAreaProps,
    x: usize,
    y: usize,
    area: UiTreeRenderArea,
) -> UiTreeRenderArea {
    let height = (scroll_area.viewport_height as usize)
        .min(area.height.saturating_sub(y.saturating_sub(area.y)))
        .max(1);
    let width = (scroll_area.viewport_width as usize)
        .min(area.width.saturating_sub(x.saturating_sub(area.x)))
        .max(1);
    UiTreeRenderArea {
        x,
        y,
        width,
        height,
        scroll_y: scroll_area.offset_y as f32,
    }
}

pub(super) fn draw_offset_scroll_area(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    node: &UiNode,
    viewport: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
    scroll_y: f32,
) {
    let source_y = scroll_y.max(0.0);
    let mut logical_y = 0.0_f32;
    let mut render_y = viewport.y as f32 - source_y;
    canvas.with_clip(
        viewport.x,
        viewport.y,
        viewport.width,
        viewport.height,
        &mut |canvas| {
            let mut context = ScrollDrawContext {
                renderer,
                canvas,
                source_y,
                area: viewport,
                palette,
                text_context: renderer.text_context(palette),
            };
            for child in node.children() {
                if logical_y < source_y + viewport.height as f32 {
                    draw_visible_node(
                        &mut context,
                        child,
                        viewport.x,
                        &mut logical_y,
                        &mut render_y,
                    );
                }
            }
        },
    );
}

pub(super) fn draw_visible_node(
    context: &mut ScrollDrawContext<'_, '_>,
    node: &UiNode,
    x: usize,
    logical_y: &mut f32,
    render_y: &mut f32,
) {
    if can_render_children_incrementally(node) {
        draw_incremental_node(context, node, x, logical_y, render_y);
    } else {
        leaf::draw(context, node, x, logical_y, render_y);
    }
}

pub(super) fn draw_incremental_node(
    context: &mut ScrollDrawContext<'_, '_>,
    node: &UiNode,
    x: usize,
    logical_y: &mut f32,
    render_y: &mut f32,
) {
    let renderer = context.renderer;
    let source_y = context.source_y;
    let area = context.area;
    let text_context = context.text_context;
    let node_top = *logical_y;
    let node_height = logical_node_height(renderer, text_context, node, x, area);
    let node_bottom = node_top + node_height;
    if node_bottom <= source_y || node_top >= source_y + area.height as f32 {
        *logical_y = node_bottom;
        *render_y += node_height;
        return;
    }
    let requested_height = dimension_px(&node.props().common.height);
    if requested_height == 0 {
        draw_visible_children(context, node, x, logical_y, render_y);
        return;
    }
    draw_clipped_incremental_children(
        context,
        node,
        x,
        logical_y,
        render_y,
        node_top,
        requested_height,
    );
}

pub(super) fn partial_scroll_source_offset(source_y: f32, node_top: f32) -> f32 {
    (source_y - node_top).max(0.0)
}

pub(super) fn logical_node_height(
    renderer: &UiTreeCanvasRenderer,
    context: UiTreeTextContext<'_>,
    node: &UiNode,
    x: usize,
    area: UiTreeRenderArea,
) -> f32 {
    if let Some(text_child) = auto_hover_text_child(node) {
        return logical_text_height(renderer, context, text_child, x, area);
    }
    if node.kind() == katana_ui_core::render_model::UiNodeKind::Text {
        return logical_text_height(renderer, context, node, x, area);
    }
    if node.kind() == katana_ui_core::render_model::UiNodeKind::Accordion
        && !node.props().interaction.open
        && dimension_px(&node.props().common.height) == 0
    {
        return UiTreeTextMetrics::for_node_with_typography(node, context.typography)
            .line_box_height;
    }
    renderer.measured_scroll_node_height(node, context, x, area) as f32
}
