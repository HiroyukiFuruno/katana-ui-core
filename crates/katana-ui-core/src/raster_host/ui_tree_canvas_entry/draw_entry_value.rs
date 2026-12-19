use super::{
    Canvas, INPUT_TEXT_X_PADDING, INPUT_TEXT_Y_PADDING, SELECT_ARROW_RIGHT_INSET,
    SELECT_ARROW_SIZE, TEXT_HEIGHT, TEXT_SIZE, TextRenderer, UiNode, UiTreeCanvasHover,
    UiTreeCanvasPalette, UiTreeEntryRenderer, entry_dimensions, input_x,
};

impl UiTreeEntryRenderer {
    pub(in super::super) fn draw_text_entry(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        palette: UiTreeCanvasPalette,
        show_label: bool,
    ) {
        let input_x = input_x(canvas, text, node, x, *y, palette, show_label);
        let (width, control_height, row_height) = entry_dimensions(node);
        Self::draw_entry_surface(canvas, node, input_x, *y, width, control_height, palette);
        Self::draw_entry_value(
            canvas,
            text,
            node,
            input_x,
            *y,
            width,
            control_height,
            palette,
        );
        *y = y.saturating_add(row_height);
    }

    pub(super) fn draw_entry_surface(
        canvas: &mut Canvas,
        node: &UiNode,
        input_x: usize,
        input_y: usize,
        width: usize,
        control_height: usize,
        palette: UiTreeCanvasPalette,
    ) {
        let background = if node.props().disabled {
            palette.background
        } else {
            palette.code_background
        };
        canvas.fill_rect(input_x, input_y, width, control_height, background);
        canvas.fill_rect(input_x, input_y, width, 1, palette.muted_border);
        canvas.fill_rect(
            input_x,
            input_y + control_height.saturating_sub(1),
            width,
            1,
            palette.muted_border,
        );
        UiTreeCanvasHover::draw_border(
            canvas,
            &node.props().common.border,
            input_x,
            input_y,
            width,
            control_height,
            palette,
        );
        UiTreeCanvasHover::draw_node_border(
            canvas,
            node,
            input_x,
            input_y,
            width,
            control_height,
            palette,
        );
    }

    pub(super) fn draw_entry_value(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        input_x: usize,
        input_y: usize,
        width: usize,
        control_height: usize,
        palette: UiTreeCanvasPalette,
    ) {
        let text_x = input_x.saturating_add(INPUT_TEXT_X_PADDING);
        let text_y = input_y.saturating_add(
            control_height
                .saturating_sub(TEXT_HEIGHT)
                .saturating_div(2)
                .saturating_add(INPUT_TEXT_Y_PADDING),
        );
        canvas.with_clip(
            text_x,
            input_y,
            width.saturating_sub(INPUT_TEXT_X_PADDING.saturating_mul(2)),
            control_height,
            &mut |canvas| {
                text.draw(
                    canvas,
                    &entry_value(node),
                    text_x,
                    text_y,
                    TEXT_SIZE,
                    if node.props().disabled {
                        palette.visual.muted
                    } else {
                        palette.text
                    },
                )
            },
        );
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
        let input_y = *y;
        let input_x = input_x(canvas, text, node, x, input_y, palette, show_label);
        let (width, control_height, _) = entry_dimensions(node);
        Self::draw_text_entry(canvas, text, node, x, y, palette, show_label);
        canvas.fill_rect(
            input_x + width.saturating_sub(SELECT_ARROW_RIGHT_INSET),
            input_y.saturating_add(
                control_height
                    .saturating_sub(SELECT_ARROW_SIZE)
                    .saturating_div(2),
            ),
            SELECT_ARROW_SIZE,
            SELECT_ARROW_SIZE,
            palette.selection,
        );
    }
}

pub(super) fn entry_value(node: &UiNode) -> String {
    if !node.props().interaction.value.is_empty() {
        return node.props().interaction.value.clone();
    }
    if !node.props().placeholder.is_empty() {
        return node.props().placeholder.clone();
    }
    node.props().label.clone()
}
