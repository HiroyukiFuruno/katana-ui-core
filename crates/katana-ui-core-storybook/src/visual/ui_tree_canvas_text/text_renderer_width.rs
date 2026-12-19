use super::{
    Canvas, TextRenderer, UiDimension, UiNode, UiTreeRenderArea, UiTreeTextContext,
    UiTreeTextDrawGeometry, UiTreeTextLines, UiTreeTextMetrics, UiTreeTextRenderer,
    UiTreeTextTable, draw_table_node, draw_text_node,
};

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
        let renderer = renderer_for_role(
            context.text,
            context.export_text,
            context.code_text,
            &node.props().font_role,
        );
        let mut metrics = UiTreeTextMetrics::for_node_with_typography(node, context.typography);
        let requested_height = dimension_px(&node.props().common.height);
        let content_x = text_content_x(node, x);
        if node.props().text.role == "table" {
            draw_table_node(
                canvas,
                context,
                node,
                content_x,
                y,
                area,
                renderer,
                metrics,
                requested_height,
            );
            return;
        }
        draw_text_node(
            canvas,
            context,
            node,
            renderer,
            &mut metrics,
            UiTreeTextDrawGeometry {
                x,
                content_x,
                y,
                area,
                requested_height,
            },
        );
    }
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

pub(super) fn padding_right(node: &UiNode) -> usize {
    dimension_px(&node.props().common.padding.right)
}

pub(super) fn margin_left(node: &UiNode) -> usize {
    dimension_px(&node.props().common.margin.left)
}

pub(super) fn margin_right(node: &UiNode) -> usize {
    dimension_px(&node.props().common.margin.right)
}

pub(super) fn text_content_x(node: &UiNode, x: usize) -> usize {
    x.saturating_add(margin_left(node))
}

pub(super) fn text_clip_width(node: &UiNode, area: UiTreeRenderArea, content_x: usize) -> usize {
    remaining_width(area, content_x)
        .saturating_sub(padding_right(node))
        .saturating_sub(margin_right(node))
        .max(1)
}

pub(super) fn text_advance_height(
    requested_height: usize,
    line_count: usize,
    metrics: UiTreeTextMetrics,
) -> usize {
    if requested_height > 0 {
        return requested_height;
    }
    line_count.saturating_mul(metrics.line_height)
}

pub(super) fn explicit_or_content_height(requested_height: usize, content_height: usize) -> usize {
    if requested_height > 0 {
        return requested_height.max(content_height);
    }
    content_height
}

pub(super) fn renderer_for_role<'a>(
    text: &'a TextRenderer,
    export_text: &'a TextRenderer,
    code_text: &'a TextRenderer,
    role: &str,
) -> &'a TextRenderer {
    if role == "code" || role == "document-code" {
        return code_text;
    }
    if role == "document-export-body" {
        return export_text;
    }
    text
}
