use super::{
    Canvas, INDENT, NODE_GAP, RichTextStyle, UiNode, UiTreeCanvasPalette, UiTreeCanvasRenderer,
    UiTreeRenderArea, UiTreeTextMetrics,
};

impl UiTreeCanvasRenderer {
    pub(in super::super) fn draw_accordion(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        if !self
            .typography
            .document_typography
            .has_fractional_baseline()
        {
            self.draw_legacy_accordion(canvas, node, x, y, area, palette);
            return;
        }
        let mut logical_y = *y as f32;
        self.draw_accordion_with_logical_cursor(canvas, node, x, &mut logical_y, area, palette);
        *y = logical_canvas_boundary(logical_y);
    }

    pub(in super::super) fn draw_accordion_with_logical_cursor(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        logical_y: &mut f32,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let document_accordion = node.props().text.role == "html-accordion";
        let metrics = UiTreeTextMetrics::for_node_with_typography(node, self.typography);
        let physical_y = logical_canvas_boundary(*logical_y);
        let logical_label_y = accordion_label_origin(*logical_y, metrics.top_margin);
        let label = accordion_label(node, document_accordion);
        self.draw_accordion_label(
            canvas,
            &label,
            x,
            physical_y,
            logical_label_y,
            metrics,
            palette,
        );
        *logical_y += accordion_header_height(metrics);
        self.draw_accordion_children(
            canvas,
            node,
            x,
            logical_y,
            area,
            palette,
            document_accordion,
        );
    }

    pub(super) fn draw_accordion_label(
        &self,
        canvas: &mut Canvas,
        label: &str,
        x: usize,
        physical_y: usize,
        logical_label_y: f32,
        metrics: UiTreeTextMetrics,
        palette: UiTreeCanvasPalette,
    ) {
        if let Some(baseline_from_line_box_top) = metrics.baseline_from_line_box_top {
            self.text.draw_signed_styled_in_line_box(
                canvas,
                label,
                x as isize,
                logical_label_y,
                metrics.line_box_height,
                baseline_from_line_box_top,
                RichTextStyle::new(metrics.font_size, palette.text),
            );
        } else {
            let integer_label_y = physical_y.saturating_add(metrics.top_margin);
            canvas.with_fractional_y_origin(logical_label_y, integer_label_y, |canvas| {
                self.text.draw(
                    canvas,
                    label,
                    x,
                    integer_label_y,
                    metrics.font_size,
                    palette.text,
                );
            });
        }
    }

    pub(super) fn draw_accordion_children(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        logical_y: &mut f32,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
        document_accordion: bool,
    ) {
        if !node.props().interaction.open {
            return;
        }
        let child_x = if document_accordion {
            x
        } else {
            x.saturating_add(INDENT)
        };
        for child in node.children() {
            self.render_node_with_logical_cursor(canvas, child, child_x, logical_y, area, palette);
        }
        if !document_accordion {
            *logical_y += NODE_GAP as f32;
        }
    }
}

pub(super) fn accordion_label(node: &UiNode, document_accordion: bool) -> String {
    if document_accordion {
        node.props().label.clone()
    } else if node.props().interaction.open {
        format!("v {}", node.props().label)
    } else {
        format!("> {}", node.props().label)
    }
}

pub(super) fn accordion_label_origin(logical_y: f32, top_margin: usize) -> f32 {
    logical_y + top_margin as f32
}

pub(super) fn accordion_header_height(metrics: UiTreeTextMetrics) -> f32 {
    metrics
        .baseline_from_line_box_top
        .map_or(metrics.line_height as f32, |_| metrics.line_box_height)
}

pub(super) fn logical_canvas_boundary(value: f32) -> usize {
    value.floor().max(0.0) as usize
}
