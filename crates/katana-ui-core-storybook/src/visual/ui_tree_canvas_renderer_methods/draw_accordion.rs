use super::{
    Canvas, INDENT, NODE_GAP, TEXT_HEIGHT, UiNode, UiTreeCanvasPalette, UiTreeCanvasRenderer,
    UiTreeRenderArea, UiTreeSettingsContext, UiTreeTextMetrics, UiVisualRole,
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
        let document_accordion = node.props().text.role == "html-accordion";
        let metrics = UiTreeTextMetrics::for_node_with_typography(node, self.typography);
        let label = if document_accordion {
            node.props().label.clone()
        } else if node.props().interaction.open {
            format!("v {}", node.props().label)
        } else {
            format!("> {}", node.props().label)
        };
        self.text.draw(
            canvas,
            &label,
            x,
            y.saturating_add(metrics.top_margin),
            metrics.font_size,
            palette.text,
        );
        *y = y.saturating_add(metrics.line_height);
        if node.props().interaction.open {
            let child_x = if document_accordion {
                x
            } else {
                x.saturating_add(INDENT)
            };
            for child in node.children() {
                self.render_node(canvas, child, child_x, y, area, palette);
            }
            if !document_accordion {
                *y = y.saturating_add(NODE_GAP);
            }
        }
    }

    pub(in super::super) fn settings_context(
        &self,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) -> UiTreeSettingsContext<'_> {
        UiTreeSettingsContext {
            renderer: self,
            text: &self.text,
            area,
            palette,
        }
    }
}

pub(super) fn hover_surface_child_clip_height(node: &UiNode, requested_height: usize) -> usize {
    if node.props().visual_role == UiVisualRole::HoverSurface {
        return requested_height.saturating_add(TEXT_HEIGHT);
    }
    requested_height
}
