use super::{
    ACCENT_WIDTH, AREA_HEIGHT, AREA_WIDTH, BODY_SIZE, Block, CHIP_TEXT_X_OFFSET,
    CROSS_ICON_ARM_DIVISOR, Canvas, ChipSpec, MIN_CROSS_ICON_SIZE, Rect, TITLE_SIZE,
    TITLE_X_OFFSET, TITLE_Y_OFFSET, TextRenderer, TextSpec, TextVerticalBox, VisualPalette,
    draw_blocks,
};

pub(in super::super) fn frame(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    x: usize,
    y: usize,
    title: &str,
) {
    frame_with_height(canvas, text, palette, x, y, AREA_HEIGHT, title);
}

pub(in super::super) fn frame_with_height(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    x: usize,
    y: usize,
    height: usize,
    title: &str,
) {
    canvas.fill_rect(x, y, AREA_WIDTH, height, palette.panel);
    canvas.stroke_rect(x, y, AREA_WIDTH, height, palette.border);
    canvas.fill_rect(x, y, ACCENT_WIDTH, height, palette.accent);
    text.draw(
        canvas,
        title,
        x + TITLE_X_OFFSET,
        y + TITLE_Y_OFFSET,
        TITLE_SIZE,
        palette.text,
    );
}

pub(in super::super) fn chip(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    rect: Rect,
    value: &str,
    fill: u32,
) {
    canvas.fill_rect(rect.x, rect.y, rect.width, rect.height, fill);
    canvas.stroke_rect(rect.x, rect.y, rect.width, rect.height, palette.border);
    text.draw_centered(
        canvas,
        value,
        rect.x + CHIP_TEXT_X_OFFSET,
        TextVerticalBox::new(rect.y, rect.height as f32),
        BODY_SIZE,
        palette.background,
    );
}

pub(in super::super) fn outline(canvas: &mut Canvas, palette: &VisualPalette, rect: Rect) {
    canvas.stroke_rect(rect.x, rect.y, rect.width, rect.height, palette.border);
}

pub(in super::super) fn fill(canvas: &mut Canvas, rect: Rect, color: u32) {
    canvas.fill_rect(rect.x, rect.y, rect.width, rect.height, color);
}

pub(in super::super) fn preview(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    origin: Rect,
    title: &str,
    blocks: &[Block],
    labels: &[TextSpec],
) {
    frame(canvas, text, palette, origin.x, origin.y, title);
    draw_blocks(canvas, palette, origin.x, origin.y, blocks);
    draw_labels(canvas, text, origin.x, origin.y, labels);
}

pub(in super::super) fn draw_labels(
    canvas: &mut Canvas,
    text: &TextRenderer,
    x: usize,
    y: usize,
    labels: &[TextSpec],
) {
    for label in labels {
        text.draw(
            canvas,
            label.value,
            x + label.x,
            y + label.y,
            label.size,
            label.color,
        );
    }
}

pub(in super::super) fn draw_chips(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    x: usize,
    y: usize,
    chips: &[ChipSpec],
) {
    for chip_spec in chips {
        chip(
            canvas,
            text,
            palette,
            chip_spec.rect.at(x, y),
            chip_spec.value,
            chip_spec.fill,
        );
    }
}

pub(in super::super) fn cross_icon(
    canvas: &mut Canvas,
    x: usize,
    y: usize,
    size: usize,
    color: u32,
) {
    let arm = size.max(MIN_CROSS_ICON_SIZE) / CROSS_ICON_ARM_DIVISOR;
    fill(canvas, Rect::new(x + arm, y, arm, size), color);
    fill(canvas, Rect::new(x, y + arm, size, arm), color);
}

impl TextSpec {
    pub(in super::super) const fn new(
        x: usize,
        y: usize,
        size: f32,
        color: u32,
        value: &'static str,
    ) -> Self {
        Self {
            x,
            y,
            size,
            color,
            value,
        }
    }
}

impl ChipSpec {
    pub(in super::super) const fn new(
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        value: &'static str,
        fill: u32,
    ) -> Self {
        Self {
            rect: Rect::new(x, y, width, height),
            value,
            fill,
        }
    }
}
