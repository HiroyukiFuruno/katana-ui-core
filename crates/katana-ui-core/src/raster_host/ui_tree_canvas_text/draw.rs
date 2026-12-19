use super::{
    Canvas, NonTableDrawRequest, UiNode, UiTreeRenderArea, UiTreeTextContext,
    UiTreeTextDrawContext, UiTreeTextDrawLayout, UiTreeTextLines, UiTreeTextMetrics,
    UiTreeTextRenderer, UiTreeTextRoleRenderer, UiTreeTextTable, dimension_px,
    draw_table_at_logical_y, draw_text_content_at_logical_y, explicit_or_content_height,
    logical_canvas_boundary, renderer_for_role, text_advance_height, text_clip_height,
    text_clip_width, text_content_x, text_line_box_height,
};

pub(in crate::raster_host) fn is_paragraph_separator(character: char) -> bool {
    matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

impl UiTreeTextRenderer {
    pub(in super::super) fn measure_node_height(
        context: UiTreeTextContext<'_>,
        node: &UiNode,
        x: usize,
        area: UiTreeRenderArea,
    ) -> usize {
        let renderer = renderer_for_role(
            context.text,
            context.export_text,
            context.code_text,
            &node.props().font_role,
        );
        let metrics = UiTreeTextMetrics::for_node_with_typography(node, context.typography);
        let content_x = text_content_x(node, x);
        let requested_height = dimension_px(&node.props().common.height);
        if node.props().text.role == "table" {
            let content_height =
                UiTreeTextTable::content_height(renderer, node, content_x, area, metrics);
            return explicit_or_content_height(requested_height, content_height);
        }
        let line_count = UiTreeTextLines::line_count(
            renderer,
            context.code_text,
            node,
            content_x,
            area,
            metrics,
        );
        text_advance_height(requested_height, line_count, metrics)
    }

    pub(in super::super) fn draw_node(
        canvas: &mut Canvas,
        context: UiTreeTextContext<'_>,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
    ) {
        let logical_y = *y as f32;
        let advance_height =
            Self::draw_node_at_logical_y(canvas, context, node, x, logical_y, area);
        *y = y.saturating_add(advance_height);
    }

    pub(in crate::raster_host) fn draw_node_at_logical_y(
        canvas: &mut Canvas,
        context: UiTreeTextContext<'_>,
        node: &UiNode,
        x: usize,
        logical_y: f32,
        area: UiTreeRenderArea,
    ) -> usize {
        let renderer = renderer_for_role(
            context.text,
            context.export_text,
            context.code_text,
            &node.props().font_role,
        );
        let metrics = UiTreeTextMetrics::for_node_with_typography(node, context.typography);
        let requested_height = dimension_px(&node.props().common.height);
        let content_x = text_content_x(node, x);
        if node.props().text.role == "table" {
            let content_height =
                UiTreeTextTable::content_height(renderer, node, content_x, area, metrics);
            let advance_height = explicit_or_content_height(requested_height, content_height);
            draw_table_at_logical_y(
                canvas,
                UiTreeTextDrawContext {
                    text: context,
                    node,
                    area,
                    renderer,
                    metrics,
                },
                UiTreeTextDrawLayout {
                    content_x,
                    logical_y,
                    clip_height: advance_height,
                    clip_width: text_clip_width(node, area, content_x),
                },
            );
            return advance_height;
        }
        draw_non_table_at_logical_y(
            canvas,
            NonTableDrawRequest {
                context: UiTreeTextDrawContext {
                    text: context,
                    node,
                    area,
                    renderer,
                    metrics,
                },
                x,
                content_x,
                logical_y,
                requested_height,
            },
        )
    }
}

pub(super) fn draw_non_table_at_logical_y(
    canvas: &mut Canvas,
    request: NonTableDrawRequest<'_>,
) -> usize {
    let mut context = request.context;
    let line_count = UiTreeTextLines::line_count(
        context.renderer,
        context.text.code_text,
        context.node,
        request.content_x,
        context.area,
        context.metrics,
    );
    let mut metrics = context.metrics;
    metrics.background_height = if request.requested_height > 0 {
        request.requested_height
    } else {
        metrics
            .background_height
            .max(text_line_box_height(line_count, metrics))
    };
    let background_y = logical_canvas_boundary(request.logical_y);
    canvas.with_fractional_y_origin(request.logical_y, background_y, |canvas| {
        UiTreeTextRoleRenderer::draw_background(
            canvas,
            context.node,
            request.x,
            background_y,
            context.area,
            context.text.palette,
            metrics,
        );
    });
    context.metrics = draw_metrics_for_node(context.node, metrics);
    draw_text_content_at_logical_y(
        canvas,
        context,
        UiTreeTextDrawLayout {
            content_x: request.content_x,
            logical_y: request.logical_y,
            clip_height: text_clip_height(request.requested_height, line_count, metrics),
            clip_width: text_clip_width(context.node, context.area, request.content_x),
        },
    );
    text_advance_height(request.requested_height, line_count, metrics)
}

pub(super) fn draw_metrics_for_node(
    _node: &UiNode,
    metrics: UiTreeTextMetrics,
) -> UiTreeTextMetrics {
    metrics
}
