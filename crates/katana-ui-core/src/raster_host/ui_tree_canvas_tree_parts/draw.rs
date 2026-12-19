use super::{
    Canvas, DISCLOSURE_COLLAPSED_LOWER_TICK_Y, DISCLOSURE_COLLAPSED_STEM_HEIGHT,
    DISCLOSURE_COLLAPSED_STEM_Y, DISCLOSURE_COLLAPSED_TICK_X, DISCLOSURE_COLLAPSED_UPPER_TICK_Y,
    DISCLOSURE_EXPANDED_BAR_HEIGHT, DISCLOSURE_EXPANDED_BAR_WIDTH, DISCLOSURE_EXPANDED_BAR_X,
    DISCLOSURE_EXPANDED_BAR_Y, DISCLOSURE_EXPANDED_STEM_WIDTH, DISCLOSURE_EXPANDED_STEM_X,
    DISCLOSURE_EXPANDED_STEM_Y, ICON_TOP_OFFSET, IMAGE_BASE_HEIGHT, IMAGE_BASE_WIDTH, IMAGE_BASE_X,
    IMAGE_BASE_Y, IMAGE_DOT_SIZE, IMAGE_DOT_X, IMAGE_DOT_Y, IMAGE_FRAME_SIZE, IMAGE_FRAME_X,
    IMAGE_FRAME_Y, IMAGE_PEAK_HEIGHT, IMAGE_PEAK_WIDTH, IMAGE_PEAK_X, IMAGE_PEAK_Y,
};

pub(super) fn draw_disclosure(canvas: &mut Canvas, expanded: bool, x: usize, y: usize, color: u32) {
    if expanded {
        canvas.fill_rect(
            x.saturating_add(DISCLOSURE_EXPANDED_BAR_X),
            y.saturating_add(DISCLOSURE_EXPANDED_BAR_Y),
            DISCLOSURE_EXPANDED_BAR_WIDTH,
            DISCLOSURE_EXPANDED_BAR_HEIGHT,
            color,
        );
        canvas.fill_rect(
            x.saturating_add(DISCLOSURE_EXPANDED_STEM_X),
            y.saturating_add(DISCLOSURE_EXPANDED_STEM_Y),
            DISCLOSURE_EXPANDED_STEM_WIDTH,
            DISCLOSURE_EXPANDED_BAR_HEIGHT,
            color,
        );
        return;
    }
    canvas.fill_rect(
        x.saturating_add(DISCLOSURE_EXPANDED_STEM_X),
        y.saturating_add(DISCLOSURE_COLLAPSED_STEM_Y),
        DISCLOSURE_EXPANDED_BAR_HEIGHT,
        DISCLOSURE_COLLAPSED_STEM_HEIGHT,
        color,
    );
    canvas.fill_rect(
        x.saturating_add(DISCLOSURE_COLLAPSED_TICK_X),
        y.saturating_add(DISCLOSURE_COLLAPSED_UPPER_TICK_Y),
        DISCLOSURE_EXPANDED_STEM_WIDTH,
        DISCLOSURE_EXPANDED_BAR_HEIGHT,
        color,
    );
    canvas.fill_rect(
        x.saturating_add(DISCLOSURE_COLLAPSED_TICK_X),
        y.saturating_add(DISCLOSURE_COLLAPSED_LOWER_TICK_Y),
        DISCLOSURE_EXPANDED_STEM_WIDTH,
        DISCLOSURE_EXPANDED_BAR_HEIGHT,
        color,
    );
}

pub(super) fn draw_image_icon(canvas: &mut Canvas, x: usize, y: usize, color: u32) {
    let icon_y = y.saturating_add(ICON_TOP_OFFSET);
    canvas.stroke_rect(
        x.saturating_add(IMAGE_FRAME_X),
        icon_y.saturating_add(IMAGE_FRAME_Y),
        IMAGE_FRAME_SIZE,
        IMAGE_FRAME_SIZE,
        color,
    );
    canvas.fill_rect(
        x.saturating_add(IMAGE_DOT_X),
        icon_y.saturating_add(IMAGE_DOT_Y),
        IMAGE_DOT_SIZE,
        IMAGE_DOT_SIZE,
        color,
    );
    canvas.fill_rect(
        x.saturating_add(IMAGE_BASE_X),
        icon_y.saturating_add(IMAGE_BASE_Y),
        IMAGE_BASE_WIDTH,
        IMAGE_BASE_HEIGHT,
        color,
    );
    canvas.fill_rect(
        x.saturating_add(IMAGE_PEAK_X),
        icon_y.saturating_add(IMAGE_PEAK_Y),
        IMAGE_PEAK_WIDTH,
        IMAGE_PEAK_HEIGHT,
        color,
    );
}
