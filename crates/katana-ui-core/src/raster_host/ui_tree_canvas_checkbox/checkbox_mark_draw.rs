use super::{
    CHECKBOX_INSET, CHECKBOX_LABEL_GAP, CHECKBOX_MARK_COLOR, CHECKBOX_SIZE, Canvas, CheckboxMark,
    DONE_MARK_KNEE_X_UNITS, DONE_MARK_LEFT_Y_UNITS, MARK_QUARTER_UNITS, MARK_THREE_QUARTER_UNITS,
    MARK_UNIT_DENOMINATOR, TEXT_HEIGHT, TEXT_SIZE, TextRenderer, UiNode, UiTreeCanvasHover,
    UiTreeCanvasPalette, UiTreeCheckboxRenderer, dimension_px, draw_blocked_mark, draw_line,
};

impl UiTreeCheckboxRenderer {
    pub(in super::super) fn draw(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        palette: UiTreeCanvasPalette,
    ) {
        let row_height = checkbox_row_height(node);
        let box_size = checkbox_box_size(row_height);
        let box_y = checkbox_y(*y, row_height, box_size);
        let mark = checkbox_mark(node);
        draw_box(canvas, x, box_y, box_size, mark.is_some(), palette);
        if let Some(mark) = mark {
            draw_mark(canvas, x, box_y, box_size, mark, checkbox_mark_color());
        }
        if !node.props().label.is_empty() {
            text.draw(
                canvas,
                &node.props().label,
                x + checkbox_label_gap(box_size),
                *y,
                TEXT_SIZE,
                palette.text,
            );
        }
        UiTreeCanvasHover::draw_node_border(
            canvas,
            node,
            x,
            *y,
            checkbox_row_width(text, node),
            row_height,
            palette,
        );
        *y = y.saturating_add(row_height);
    }
}

pub(in super::super) fn checkbox_row_height(node: &UiNode) -> usize {
    dimension_px(&node.props().common.height).max(TEXT_HEIGHT)
}

pub(super) fn checkbox_box_size(row_height: usize) -> usize {
    row_height
        .saturating_sub(CHECKBOX_INSET.saturating_mul(2))
        .clamp(1, CHECKBOX_SIZE)
}

pub(super) fn checkbox_y(y: usize, row_height: usize, box_size: usize) -> usize {
    y.saturating_add(row_height.saturating_sub(box_size) / 2)
}

pub(super) fn checkbox_label_gap(box_size: usize) -> usize {
    box_size.saturating_add(CHECKBOX_LABEL_GAP)
}

pub(super) fn draw_box(
    canvas: &mut Canvas,
    x: usize,
    y: usize,
    size: usize,
    filled: bool,
    palette: UiTreeCanvasPalette,
) {
    if filled {
        canvas.fill_rect(x, y, size, size, palette.selection);
        canvas.stroke_rect(x, y, size, size, palette.selection);
        return;
    }
    canvas.fill_rect(x, y, size, size, palette.preview_background);
    canvas.stroke_rect(x, y, size, size, palette.muted_border);
}

pub(super) fn checkbox_mark_color() -> u32 {
    CHECKBOX_MARK_COLOR
}

pub(super) fn draw_mark(
    canvas: &mut Canvas,
    x: usize,
    y: usize,
    size: usize,
    mark: CheckboxMark,
    color: u32,
) {
    match mark {
        CheckboxMark::Done => draw_done_mark(canvas, x, y, size, color),
        CheckboxMark::Progress => draw_progress_mark(canvas, x, y, size, color),
        CheckboxMark::Blocked => draw_blocked_mark(canvas, x, y, size, color),
    }
}

pub(super) fn draw_done_mark(canvas: &mut Canvas, x: usize, y: usize, size: usize, color: u32) {
    draw_line(
        canvas,
        (
            x + scaled_mark_coord(size, MARK_QUARTER_UNITS),
            y + scaled_mark_coord(size, DONE_MARK_LEFT_Y_UNITS),
        ),
        (
            x + scaled_mark_coord(size, DONE_MARK_KNEE_X_UNITS),
            y + scaled_mark_coord(size, MARK_THREE_QUARTER_UNITS),
        ),
        size,
        color,
    );
    draw_line(
        canvas,
        (
            x + scaled_mark_coord(size, DONE_MARK_KNEE_X_UNITS),
            y + scaled_mark_coord(size, MARK_THREE_QUARTER_UNITS),
        ),
        (
            x + scaled_mark_coord(size, MARK_THREE_QUARTER_UNITS),
            y + scaled_mark_coord(size, MARK_QUARTER_UNITS),
        ),
        size,
        color,
    );
}

pub(super) fn draw_progress_mark(canvas: &mut Canvas, x: usize, y: usize, size: usize, color: u32) {
    draw_line(
        canvas,
        (
            x + scaled_mark_coord(size, MARK_QUARTER_UNITS),
            y + scaled_mark_coord(size, MARK_THREE_QUARTER_UNITS),
        ),
        (
            x + scaled_mark_coord(size, MARK_THREE_QUARTER_UNITS),
            y + scaled_mark_coord(size, MARK_QUARTER_UNITS),
        ),
        size,
        color,
    );
}

pub(super) fn scaled_mark_coord(size: usize, units: usize) -> usize {
    size.saturating_mul(units) / MARK_UNIT_DENOMINATOR
}

pub(in super::super) fn checkbox_row_width(text: &TextRenderer, node: &UiNode) -> usize {
    if node.props().label.is_empty() {
        return checkbox_box_size(checkbox_row_height(node));
    }
    let box_size = checkbox_box_size(checkbox_row_height(node));
    checkbox_label_gap(box_size).saturating_add(text.measure_width(&node.props().label, TEXT_SIZE))
}

pub(super) fn checkbox_mark(node: &UiNode) -> Option<CheckboxMark> {
    match node.props().interaction.value.as_str() {
        "[x]" | "[X]" => Some(CheckboxMark::Done),
        "[/]" => Some(CheckboxMark::Progress),
        "[-]" => Some(CheckboxMark::Blocked),
        _ if node.props().checked => Some(CheckboxMark::Done),
        _ => None,
    }
}
