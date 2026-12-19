use super::{
    Canvas, PartialNodeDrawRequest, UiNode, UiNodeKind, UiTreeCanvasPalette, UiTreeCanvasRenderer,
    UiTreeRenderArea, blit_partial_canvas, can_render_partial_hover_text_surface,
    can_render_partial_media_frame_stack, can_render_partial_node_in_viewport,
    draw_partially_visible_hover_text_surface, draw_partially_visible_media_frame_stack,
    partial_node_inner_scroll_y, partial_node_temp_height,
};

pub(in super::super) fn draw_partially_visible_node(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    node: &UiNode,
    x: usize,
    node_height: usize,
    source_y: f32,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
) {
    let request = PartialNodeDrawRequest {
        node,
        x,
        node_height,
        source_y: source_y.max(0.0),
        area,
        palette,
    };
    if request.source_y >= request.node_height as f32 {
        return;
    }
    if draw_partially_visible_special_node(renderer, canvas, request) {
        return;
    }
    draw_partially_visible_canvas(renderer, canvas, request);
}

pub(super) fn draw_partially_visible_special_node(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    request: PartialNodeDrawRequest<'_>,
) -> bool {
    if request.node.kind() == UiNodeKind::ImageSurface {
        draw_partially_visible_image_node(
            renderer,
            canvas,
            request.node,
            request.x,
            request.source_y,
            request.area,
            request.palette,
        );
        return true;
    }
    if can_render_partial_hover_text_surface(request.node) {
        draw_partially_visible_hover_text_surface(
            renderer,
            canvas,
            request.node,
            request.x,
            request.source_y,
            request.area,
            request.palette,
            request.node_height,
        );
        return true;
    }
    if can_render_partial_media_frame_stack(request.node) {
        draw_partially_visible_media_frame_stack(
            renderer,
            canvas,
            request.node,
            request.x,
            request.node_height,
            request.source_y,
            request.area,
            request.palette,
        );
        return true;
    }
    false
}

pub(super) fn draw_partially_visible_canvas(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    request: PartialNodeDrawRequest<'_>,
) {
    let temp_height =
        partial_node_temp_height(request.node, request.node_height, request.area.height);
    let mut temp = Canvas::new_scaled_with_logical_phase(
        request.area.width,
        temp_height,
        canvas.scale_factor(),
        canvas.logical_phase_x().saturating_add(request.area.x),
        partial_canvas_phase(canvas, request.area, request.source_y),
        request.palette.background,
    );
    let mut temp_y = 0;
    let local_x = request.x.saturating_sub(request.area.x);
    renderer.render_node(
        &mut temp,
        request.node,
        local_x,
        &mut temp_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: request.area.width,
            height: temp_height,
            scroll_y: partial_node_inner_scroll_y(request.node, request.source_y),
        },
        request.palette,
    );
    let blit_source_y = if can_render_partial_node_in_viewport(request.node) {
        0
    } else {
        temp.fractional_to_physical_y(request.source_y)
    };
    blit_partial_canvas(
        canvas,
        &temp,
        request.area,
        request.source_y,
        can_render_partial_node_in_viewport(request.node),
        blit_source_y,
    );
}

pub(super) fn draw_partially_visible_image_node(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    node: &UiNode,
    x: usize,
    source_y: f32,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
) {
    let mut draw_y = area.y;
    renderer.render_node(
        canvas,
        node,
        x,
        &mut draw_y,
        UiTreeRenderArea {
            x: area.x,
            y: area.y,
            width: area.width,
            height: area.height,
            scroll_y: source_y,
        },
        palette,
    );
}

pub(super) fn partial_canvas_phase(canvas: &Canvas, area: UiTreeRenderArea, source_y: f32) -> f64 {
    canvas.effective_logical_phase_y() + area.y as f64 - f64::from(source_y)
}
