use super::{
    Canvas, UiNode, UiTreeCanvasPalette, UiTreeCanvasRenderer, UiTreeRenderArea, UiTreeTextContext,
    UiTreeTextRenderer, dimension_px, is_outside_vertical_viewport, remaining_width,
};

impl UiTreeCanvasRenderer {
    pub(in super::super) fn measured_scroll_node_height(
        &self,
        node: &UiNode,
        text_context: UiTreeTextContext<'_>,
        x: usize,
        area: UiTreeRenderArea,
    ) -> usize {
        self.scroll_height_cache
            .borrow_mut()
            .height(node, text_context, x, area)
    }

    pub(in super::super) fn text_context(
        &self,
        palette: UiTreeCanvasPalette,
    ) -> UiTreeTextContext<'_> {
        UiTreeTextContext {
            text: &self.document_text,
            export_text: &self.export_text,
            code_text: &self.code_text,
            palette,
            typography: self.typography,
        }
    }

    pub(super) fn draw_text_node_with_height(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
        requested_height: usize,
    ) {
        let start_y = *y;

        let text_context = UiTreeTextContext {
            text: &self.document_text,
            export_text: &self.export_text,
            code_text: &self.code_text,
            palette,
            typography: self.typography,
        };
        if requested_height > 0 {
            canvas.with_clip(
                x,
                start_y,
                remaining_width(area, x),
                requested_height,
                &mut |canvas| {
                    UiTreeTextRenderer::draw_node(canvas, text_context, node, x, y, area);
                },
            );
        } else {
            UiTreeTextRenderer::draw_node(canvas, text_context, node, x, y, area);
        }
    }
}

pub(super) fn visible_node_height(
    node: &UiNode,
    y: &mut usize,
    area: UiTreeRenderArea,
) -> Option<usize> {
    let requested_height = dimension_px(&node.props().common.height);
    if requested_height > 0 && is_outside_vertical_viewport(*y, requested_height, area) {
        *y = y.saturating_add(requested_height);
        return None;
    }
    Some(requested_height)
}
