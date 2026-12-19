use super::{
    Canvas, DISCLOSURE_GAP, DISCLOSURE_WIDTH, FILE_BODY_HEIGHT, FILE_BODY_WIDTH, FILE_BODY_X,
    FILE_BODY_Y, FILE_CORNER_SIZE, FILE_CORNER_X, FILE_CORNER_Y, FOLDER_BODY_HEIGHT,
    FOLDER_BODY_WIDTH, FOLDER_BODY_X, FOLDER_BODY_Y, FOLDER_OPEN_LIP_HEIGHT, FOLDER_OPEN_LIP_WIDTH,
    FOLDER_OPEN_LIP_X, FOLDER_OPEN_LIP_Y, FOLDER_TAB_HEIGHT, FOLDER_TAB_WIDTH, FOLDER_TAB_X,
    FOLDER_TAB_Y, ICON_GAP, ICON_TOP_OFFSET, ICON_WIDTH, INDENT, LINE_OFFSET,
    MARKDOWN_BRIDGE_HEIGHT, MARKDOWN_BRIDGE_WIDTH, MARKDOWN_BRIDGE_X, MARKDOWN_BRIDGE_Y,
    MARKDOWN_LEFT_STEM_X, MARKDOWN_RIGHT_STEM_X, MARKDOWN_STEM_HEIGHT, MARKDOWN_STEM_WIDTH,
    MARKDOWN_STEM_Y, UiTreeNodeKind, draw_disclosure, draw_image_icon,
};

pub(in super::super) fn row_background_width(area_width: usize, area_x: usize, x: usize) -> usize {
    area_width.saturating_sub(x.saturating_sub(area_x))
}

pub(in super::super) fn content_x(x: usize, depth: usize) -> usize {
    x.saturating_add(depth.saturating_mul(INDENT))
}

pub(in super::super) fn line_x(x: usize, depth: usize) -> usize {
    x.saturating_add(depth.saturating_mul(INDENT))
        .saturating_add(LINE_OFFSET)
}

pub(in super::super) fn label_x(x: usize, depth: usize, icons_visible: bool) -> usize {
    let start = content_x(x, depth);
    if !icons_visible {
        return start;
    }
    start
        .saturating_add(DISCLOSURE_WIDTH)
        .saturating_add(DISCLOSURE_GAP)
        .saturating_add(ICON_WIDTH)
        .saturating_add(ICON_GAP)
}

pub(in super::super) fn draw_affordance(
    canvas: &mut Canvas,
    kind: UiTreeNodeKind,
    expanded: bool,
    directory_icon: &str,
    file_icon: &str,
    x: usize,
    y: usize,
    color: u32,
) {
    match kind {
        UiTreeNodeKind::Directory => {
            draw_directory_affordance(canvas, expanded, directory_icon, x, y, color);
        }
        UiTreeNodeKind::File => draw_file_affordance(canvas, file_icon, x, y, color),
    }
}

pub(super) fn draw_directory_affordance(
    canvas: &mut Canvas,
    expanded: bool,
    directory_icon: &str,
    x: usize,
    y: usize,
    color: u32,
) {
    draw_disclosure(canvas, expanded, x, y, color);
    draw_directory_icon(
        canvas,
        x.saturating_add(DISCLOSURE_WIDTH)
            .saturating_add(DISCLOSURE_GAP),
        y,
        expanded || directory_icon.contains("open"),
        color,
    );
}

pub(super) fn draw_file_affordance(
    canvas: &mut Canvas,
    icon: &str,
    x: usize,
    y: usize,
    color: u32,
) {
    let icon_x = x
        .saturating_add(DISCLOSURE_WIDTH)
        .saturating_add(DISCLOSURE_GAP);
    if icon.contains("markdown") || icon == "md" {
        draw_markdown_icon(canvas, icon_x, y, color);
        return;
    }
    if icon.contains("image") {
        draw_image_icon(canvas, icon_x, y, color);
        return;
    }
    draw_file_icon(canvas, icon_x, y, color);
}

pub(super) fn draw_directory_icon(canvas: &mut Canvas, x: usize, y: usize, open: bool, color: u32) {
    let icon_y = y.saturating_add(ICON_TOP_OFFSET);
    canvas.stroke_rect(
        x.saturating_add(FOLDER_BODY_X),
        icon_y.saturating_add(FOLDER_BODY_Y),
        FOLDER_BODY_WIDTH,
        FOLDER_BODY_HEIGHT,
        color,
    );
    canvas.stroke_rect(
        x.saturating_add(FOLDER_TAB_X),
        icon_y.saturating_add(FOLDER_TAB_Y),
        FOLDER_TAB_WIDTH,
        FOLDER_TAB_HEIGHT,
        color,
    );
    if open {
        canvas.fill_rect(
            x.saturating_add(FOLDER_OPEN_LIP_X),
            icon_y.saturating_add(FOLDER_OPEN_LIP_Y),
            FOLDER_OPEN_LIP_WIDTH,
            FOLDER_OPEN_LIP_HEIGHT,
            color,
        );
    }
}

pub(super) fn draw_file_icon(canvas: &mut Canvas, x: usize, y: usize, color: u32) {
    let icon_y = y.saturating_add(ICON_TOP_OFFSET);
    canvas.stroke_rect(
        x.saturating_add(FILE_BODY_X),
        icon_y.saturating_add(FILE_BODY_Y),
        FILE_BODY_WIDTH,
        FILE_BODY_HEIGHT,
        color,
    );
    canvas.fill_rect(
        x.saturating_add(FILE_CORNER_X),
        icon_y.saturating_add(FILE_CORNER_Y),
        FILE_CORNER_SIZE,
        FILE_CORNER_SIZE,
        color,
    );
}

pub(super) fn draw_markdown_icon(canvas: &mut Canvas, x: usize, y: usize, color: u32) {
    draw_file_icon(canvas, x, y, color);
    let icon_y = y.saturating_add(ICON_TOP_OFFSET);
    canvas.fill_rect(
        x.saturating_add(MARKDOWN_LEFT_STEM_X),
        icon_y.saturating_add(MARKDOWN_STEM_Y),
        MARKDOWN_STEM_WIDTH,
        MARKDOWN_STEM_HEIGHT,
        color,
    );
    canvas.fill_rect(
        x.saturating_add(MARKDOWN_RIGHT_STEM_X),
        icon_y.saturating_add(MARKDOWN_STEM_Y),
        MARKDOWN_STEM_WIDTH,
        MARKDOWN_STEM_HEIGHT,
        color,
    );
    canvas.fill_rect(
        x.saturating_add(MARKDOWN_BRIDGE_X),
        icon_y.saturating_add(MARKDOWN_BRIDGE_Y),
        MARKDOWN_BRIDGE_WIDTH,
        MARKDOWN_BRIDGE_HEIGHT,
        color,
    );
}
