use super::{
    Canvas, UiNode, UiNodeKind, UiTreeCanvasPalette, UiTreeCanvasRenderer, UiTreeRenderArea,
    UiTreeTextRenderer, dimension_px, draw_hover_background, has_absolute_child,
    is_outside_vertical_viewport, logical_canvas_boundary, remaining_width,
};

impl UiTreeCanvasRenderer {
    pub(in crate::raster_host) fn render_node_with_logical_cursor(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        logical_y: &mut f32,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let physical_y = logical_canvas_boundary(*logical_y);
        canvas.with_fractional_y_origin(*logical_y, physical_y, |canvas| {
            draw_hover_background(canvas, node, x, physical_y, area, palette);
        });
        match node.kind() {
            UiNodeKind::Text => {
                self.draw_text_with_logical_cursor(canvas, node, x, logical_y, area, palette)
            }
            UiNodeKind::Accordion => {
                self.draw_sized_accordion_with_logical_cursor(
                    canvas, node, x, logical_y, area, palette,
                );
            }
            UiNodeKind::Row => {
                self.draw_row_with_logical_cursor(canvas, node, x, logical_y, area, palette);
            }
            UiNodeKind::Stack if has_absolute_child(node) => {
                self.draw_overlay_stack_with_logical_cursor(
                    canvas, node, x, logical_y, area, palette,
                );
            }
            UiNodeKind::AlignCenter
            | UiNodeKind::AlignNode
            | UiNodeKind::Card
            | UiNodeKind::Column
            | UiNodeKind::List
            | UiNodeKind::Stack => {
                self.draw_container_with_logical_cursor(canvas, node, x, logical_y, area, palette);
            }
            _ => self
                .draw_integer_node_with_logical_cursor(canvas, node, x, logical_y, area, palette),
        }
    }

    pub(super) fn draw_overlay_stack_with_logical_cursor(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        logical_y: &mut f32,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let logical_start = *logical_y;
        let physical_start = logical_canvas_boundary(logical_start);
        let mut physical_y = physical_start;
        canvas.with_fractional_y_origin(logical_start, physical_start, |canvas| {
            self.draw_overlay_stack(canvas, node, x, &mut physical_y, area, palette);
        });
        *logical_y += physical_y.saturating_sub(physical_start) as f32;
    }

    pub(super) fn draw_text_with_logical_cursor(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        logical_y: &mut f32,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let requested_height = dimension_px(&node.props().common.height);
        let logical_start = *logical_y;
        let mut draw = |canvas: &mut Canvas| {
            UiTreeTextRenderer::draw_node_with_logical_cursor(
                canvas,
                self.text_context(palette),
                node,
                x,
                logical_y,
                area,
            );
        };
        if requested_height > 0 {
            canvas.with_clip_at_logical_y(
                x,
                logical_start,
                remaining_width(area, x),
                requested_height as f32,
                &mut draw,
            );
        } else {
            draw(canvas);
        }
    }

    pub(super) fn draw_integer_node_with_logical_cursor(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        logical_y: &mut f32,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let physical_start = logical_canvas_boundary(*logical_y);
        let height = self.measured_scroll_node_height(node, self.text_context(palette), x, area);
        if is_outside_vertical_viewport(physical_start, height, area) {
            *logical_y += height as f32;
            return;
        }
        let mut physical_y = physical_start;
        canvas.with_fractional_y_origin(*logical_y, physical_start, |canvas| {
            self.render_node(canvas, node, x, &mut physical_y, area, palette);
        });
        *logical_y += physical_y.saturating_sub(physical_start) as f32;
    }
}
