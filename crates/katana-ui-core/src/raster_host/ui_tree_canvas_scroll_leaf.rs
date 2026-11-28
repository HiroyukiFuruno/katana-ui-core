use super::{
    ScrollDrawContext, UiNode, UiTreeRenderArea, UiTreeTextRenderer, draw_partially_visible_node,
    logical_node_height, logical_text_height, partial_scroll_source_offset,
};

pub(super) fn draw(
    context: &mut ScrollDrawContext<'_, '_>,
    node: &UiNode,
    x: usize,
    logical_y: &mut f32,
    render_y: &mut f32,
) {
    let renderer = context.renderer;
    let source_y = context.source_y;
    let area = context.area;
    let node_top = *logical_y;
    let node_height = logical_node_height(renderer, context.text_context, node, x, area).max(1.0);
    let node_bottom = node_top + node_height;
    *logical_y = node_bottom;
    if node_bottom <= source_y || node_top >= source_y + area.height as f32 {
        *render_y += node_height;
        return;
    }
    if node_top >= source_y {
        draw_fully_visible(context, node, x, logical_y, render_y, node_top);
    } else {
        draw_partially_visible(context, node, x, render_y, node_height, node_top);
    }
}

fn draw_fully_visible(
    context: &mut ScrollDrawContext<'_, '_>,
    node: &UiNode,
    x: usize,
    logical_y: &mut f32,
    render_y: &mut f32,
    node_top: f32,
) {
    let renderer = context.renderer;
    let area = context.area;
    let text_context = context.text_context;
    let render_start = *render_y;
    let render_area = UiTreeRenderArea {
        scroll_y: 0.0,
        ..area
    };
    if node.kind() == katana_ui_core::render_model::UiNodeKind::Text {
        UiTreeTextRenderer::draw_node_at_logical_y(
            context.canvas,
            text_context,
            node,
            x,
            *render_y,
            render_area,
        );
        *render_y += logical_text_height(renderer, text_context, node, x, area);
    } else {
        renderer.render_node_with_logical_cursor(
            context.canvas,
            node,
            x,
            render_y,
            render_area,
            context.palette,
        );
        *logical_y = node_top + (*render_y - render_start);
    }
}

fn draw_partially_visible(
    context: &mut ScrollDrawContext<'_, '_>,
    node: &UiNode,
    x: usize,
    render_y: &mut f32,
    node_height: f32,
    node_top: f32,
) {
    draw_partially_visible_node(
        context.renderer,
        context.canvas,
        node,
        x,
        node_height.ceil() as usize,
        partial_scroll_source_offset(context.source_y, node_top),
        context.area,
        context.palette,
    );
    *render_y += node_height;
}
