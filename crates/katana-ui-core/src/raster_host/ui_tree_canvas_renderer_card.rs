use super::{
    Canvas, UiNode, UiNodeKind, UiTreeCanvasPalette, UiTreeCanvasRenderer, UiTreeRenderArea,
    dimension_px, remaining_width,
};
use crate::raster_host::ui_tree_canvas_hover::UiTreeCanvasHover;
use katana_ui_core::render_model::UiVariant;

impl UiTreeCanvasRenderer {
    pub(super) fn draw_card_surface(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        if node.kind() != UiNodeKind::Card {
            return;
        }
        let width = card_width(node, x, area);
        let height = card_height(self, node, x, area, palette);
        let border = card_border(node);
        if node.props().variant == UiVariant::Filled {
            canvas.fill_round_rect(
                x,
                y,
                width,
                height,
                usize::from(border.radius_px),
                palette.visual.surface,
            );
        }
        UiTreeCanvasHover::draw_border(canvas, border, x, y, width, height, palette);
    }
}

fn card_width(node: &UiNode, x: usize, area: UiTreeRenderArea) -> usize {
    let requested = dimension_px(&node.props().common.width);
    if requested > 0 {
        requested.min(remaining_width(area, x))
    } else {
        remaining_width(area, x)
    }
}

fn card_height(
    renderer: &UiTreeCanvasRenderer,
    node: &UiNode,
    x: usize,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
) -> usize {
    let requested = dimension_px(&node.props().common.height);
    if requested > 0 {
        requested
    } else {
        renderer.measured_scroll_node_height(node, renderer.text_context(palette), x, area)
    }
}

fn card_border(node: &UiNode) -> &katana_ui_core::render_model::UiBorder {
    if node.props().interaction.hovered && !node.props().disabled {
        &node.props().common.hover_border
    } else {
        &node.props().common.border
    }
}
