use super::{
    BUTTON_DEFAULT_ROW_GAP, BUTTON_LABEL_X_PADDING, COMPACT_BUTTON_LABEL_Y_OFFSET, Canvas,
    SURFACE_ICON_SIZE, SvgIconRaster, TEXT_HEIGHT, TEXT_SIZE, TextRenderer, UiNode,
    UiTreeCanvasHover, UiTreeCanvasPalette, UiTreeCheckboxRenderer, UiTreeControlRenderer,
    UiTreeLoadingRenderer, UiTreeRenderArea, UiTreeSeparatorRenderer, UiVariant, button_dimensions,
    dimension_px, surface_icon_role,
};

impl UiTreeControlRenderer {
    pub(in super::super) fn draw_checkbox(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        palette: UiTreeCanvasPalette,
    ) {
        UiTreeCheckboxRenderer::draw(canvas, text, node, x, y, palette);
    }

    pub(in super::super) fn draw_divider(
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        UiTreeSeparatorRenderer::draw_divider(canvas, node, x, y, area, palette);
    }

    pub(in super::super) fn draw_loading(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        palette: UiTreeCanvasPalette,
    ) {
        UiTreeLoadingRenderer::draw(canvas, text, node, x, y, palette);
    }

    pub(in super::super) fn draw_button(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        palette: UiTreeCanvasPalette,
    ) {
        let (width, height) = button_dimensions(node);
        if is_icon_button(node) {
            Self::draw_icon_button(canvas, text, node, x, *y, width, height, palette);
        } else if is_outline_button(node) {
            Self::draw_outline_button(canvas, text, node, x, *y, width, height, palette);
        } else {
            canvas.fill_rect(x, *y, width, height, palette.selection);
            Self::draw_button_label(
                canvas,
                text,
                node,
                x.saturating_add(BUTTON_LABEL_X_PADDING),
                *y,
                height,
                palette,
            );
        }
        UiTreeCanvasHover::draw_node_border(canvas, node, x, *y, width, height, palette);
        let requested_height = dimension_px(&node.props().common.height);
        if requested_height == 0 {
            *y = y.saturating_add(TEXT_HEIGHT + BUTTON_DEFAULT_ROW_GAP);
        }
    }

    pub(super) fn draw_icon_button(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        palette: UiTreeCanvasPalette,
    ) {
        if surface_icon_role(node).is_some() {
            Self::draw_surface_icon(canvas, node, x, y, width, height, palette.text);
            return;
        }
        let label_width = text.measure_width(&node.props().label, TEXT_SIZE);
        let label_x = x.saturating_add(width.saturating_sub(label_width) / 2);
        Self::draw_button_label(canvas, text, node, label_x, y, height, palette);
    }

    pub(super) fn draw_surface_icon(
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        color: u32,
    ) {
        let left = x.saturating_add(width.saturating_sub(SURFACE_ICON_SIZE) / 2);
        let top = y.saturating_add(height.saturating_sub(SURFACE_ICON_SIZE) / 2);
        let icon = &node.props().icon;
        let _ = SvgIconRaster::draw(canvas, icon, left, top, SURFACE_ICON_SIZE, color);
    }

    pub(super) fn draw_outline_button(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        palette: UiTreeCanvasPalette,
    ) {
        canvas.stroke_rect(x, y, width, height, palette.muted_border);
        let label_width = text.measure_width(&node.props().label, TEXT_SIZE);
        let label_x = x.saturating_add(width.saturating_sub(label_width) / 2);
        Self::draw_button_label(canvas, text, node, label_x, y, height, palette);
    }

    pub(super) fn draw_button_label(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: usize,
        height: usize,
        palette: UiTreeCanvasPalette,
    ) {
        if node.props().label.is_empty() {
            return;
        }
        let label_y = if height <= TEXT_HEIGHT {
            y.saturating_add(COMPACT_BUTTON_LABEL_Y_OFFSET)
        } else {
            y.saturating_add(height.saturating_sub(TEXT_HEIGHT) / 2)
        };
        text.draw(
            canvas,
            &node.props().label,
            x,
            label_y,
            TEXT_SIZE,
            palette.text,
        );
    }
}

pub(super) fn is_icon_button(node: &UiNode) -> bool {
    matches!(node.props().variant, UiVariant::Icon)
}

pub(super) fn is_outline_button(node: &UiNode) -> bool {
    matches!(node.props().variant, UiVariant::Outline)
}
