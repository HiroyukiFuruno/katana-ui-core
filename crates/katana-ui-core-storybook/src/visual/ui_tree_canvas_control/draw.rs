use super::{
    Canvas, TEXT_HEIGHT, TEXT_SIZE, TOGGLE_LABEL_GAP, TOGGLE_LABEL_Y_OFFSET, TextRenderer, UiNode,
    UiTreeCanvasHover, UiTreeCanvasPalette, UiTreeControlRenderer, UiTreeEntryRenderer,
    switch_control, toggle_dimensions,
};

impl UiTreeControlRenderer {
    pub(in super::super) fn draw_toggle(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        palette: UiTreeCanvasPalette,
        show_label: bool,
    ) {
        let (toggle_width, toggle_height) = toggle_dimensions();
        switch_control::draw_switch(
            canvas,
            &palette.visual,
            x,
            *y,
            toggle_width,
            toggle_height,
            node.props().checked,
        );
        UiTreeCanvasHover::draw_node_border(
            canvas,
            node,
            x,
            *y,
            toggle_width,
            toggle_height,
            palette,
        );
        if show_label {
            text.draw(
                canvas,
                &node.props().label,
                x + toggle_width + TOGGLE_LABEL_GAP,
                (*y).saturating_add(TOGGLE_LABEL_Y_OFFSET),
                TEXT_SIZE,
                palette.text,
            );
        }
        *y = y.saturating_add(toggle_height.max(TEXT_HEIGHT));
    }

    pub(in super::super) fn draw_text_entry(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        palette: UiTreeCanvasPalette,
        show_label: bool,
    ) {
        UiTreeEntryRenderer::draw_text_entry(canvas, text, node, x, y, palette, show_label);
    }

    pub(in super::super) fn draw_select(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        palette: UiTreeCanvasPalette,
        show_label: bool,
    ) {
        UiTreeEntryRenderer::draw_select(canvas, text, node, x, y, palette, show_label);
    }
}

pub(super) fn surface_icon_role(node: &UiNode) -> Option<&str> {
    let role = node.props().icon.role.as_str();
    if role.starts_with("surface.") {
        Some(role)
    } else {
        None
    }
}
