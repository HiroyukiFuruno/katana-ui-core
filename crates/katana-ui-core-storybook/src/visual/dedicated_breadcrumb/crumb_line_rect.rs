use super::{
    BAR_HEIGHT, BAR_WIDTH, BAR_X, BAR_Y, BLOCK_COUNT, Block, CRUMB_HEIGHT, CRUMB_WIDTH, CRUMB_Y,
    Canvas, FILE_CRUMB_INDEX, FILE_X, LABEL_COUNT, LABEL_X_OFFSET, LABEL_Y_OFFSET, LINE_HEIGHT,
    LINE_Y, LayoutRect, OVERFLOW_HEIGHT, OVERFLOW_WIDTH, OVERFLOW_X, OVERFLOW_Y,
    PATH_LABEL_X_OFFSET, ROOT_CRUMB_INDEX, ROOT_X, Rect, SRC_CRUMB_INDEX, SRC_X, STATUS_HEIGHT,
    STATUS_TEXT_Y_OFFSET, STATUS_WIDTH, STATUS_X, STATUS_Y, ScenarioContext, TextRenderer,
    TextSpec, VisualPalette, active_index, bar_fill, common, crumb_fill, crumb_rect_from_origin,
    crumb_text, m, overflow_fill, state_label, theme_line_fill,
};

pub(in super::super) fn breadcrumb(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::preview(
        canvas,
        text,
        palette,
        Rect::new(x, y, m::PX_0, m::PX_0),
        "Breadcrumb",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    let active = active_index(scenario);
    [
        breadcrumb_bar(palette, scenario),
        crumb_block(palette, active, ROOT_X, ROOT_CRUMB_INDEX),
        crumb_block(palette, active, SRC_X, SRC_CRUMB_INDEX),
        crumb_block(palette, active, FILE_X, FILE_CRUMB_INDEX),
        overflow_block(palette, scenario),
        active_line(palette, scenario, active),
        status_panel(palette),
        top_line(palette, scenario),
    ]
}

pub(super) fn breadcrumb_bar(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        BAR_X,
        BAR_Y,
        BAR_WIDTH,
        BAR_HEIGHT,
        bar_fill(palette, scenario),
    )
}

pub(super) fn crumb_block(palette: &VisualPalette, active: usize, x: usize, index: usize) -> Block {
    Block::outlined(
        x,
        CRUMB_Y,
        CRUMB_WIDTH,
        CRUMB_HEIGHT,
        crumb_fill(palette, active, index),
    )
}

pub(super) fn overflow_block(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        OVERFLOW_X,
        OVERFLOW_Y,
        OVERFLOW_WIDTH,
        OVERFLOW_HEIGHT,
        overflow_fill(palette, scenario),
    )
}

pub(super) fn active_line(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    active: usize,
) -> Block {
    Block::new(
        active_line_x(active),
        LINE_Y,
        CRUMB_WIDTH,
        LINE_HEIGHT,
        theme_line_fill(palette, scenario),
    )
}

pub(super) fn status_panel(palette: &VisualPalette) -> Block {
    Block::outlined(
        STATUS_X,
        STATUS_Y,
        STATUS_WIDTH,
        STATUS_HEIGHT,
        palette.panel,
    )
}

pub(super) fn top_line(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::new(
        BAR_X,
        BAR_Y,
        BAR_WIDTH,
        LINE_HEIGHT,
        theme_line_fill(palette, scenario),
    )
}

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    let active = active_index(scenario);
    [
        TextSpec::new(
            ROOT_X + LABEL_X_OFFSET,
            CRUMB_Y + LABEL_Y_OFFSET,
            m::FONT_7,
            crumb_text(palette, active, m::PX_0),
            "Root",
        ),
        TextSpec::new(
            SRC_X + LABEL_X_OFFSET,
            CRUMB_Y + LABEL_Y_OFFSET,
            m::FONT_7,
            crumb_text(palette, active, m::PX_1),
            "src",
        ),
        TextSpec::new(
            FILE_X + LABEL_X_OFFSET,
            CRUMB_Y + LABEL_Y_OFFSET,
            m::FONT_7,
            crumb_text(palette, active, m::PX_2),
            "lib.rs",
        ),
        TextSpec::new(
            OVERFLOW_X + LABEL_X_OFFSET,
            OVERFLOW_Y + LABEL_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            "more",
        ),
        TextSpec::new(
            STATUS_X + LABEL_X_OFFSET,
            STATUS_Y + STATUS_TEXT_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            state_label(scenario),
        ),
        TextSpec::new(
            BAR_X + BAR_WIDTH - PATH_LABEL_X_OFFSET,
            STATUS_Y + STATUS_TEXT_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            "path nav",
        ),
    ]
}

pub(super) fn active_line_x(active: usize) -> usize {
    ROOT_X + (CRUMB_WIDTH + m::PX_18) * active
}

pub(in super::super) fn root_crumb_rect(origin_x: usize, origin_y: usize) -> LayoutRect {
    crumb_rect_from_origin(origin_x, origin_y, ROOT_CRUMB_INDEX)
}

pub(in super::super) fn src_crumb_rect(origin_x: usize, origin_y: usize) -> LayoutRect {
    crumb_rect_from_origin(origin_x, origin_y, SRC_CRUMB_INDEX)
}

pub(in super::super) fn file_crumb_rect(origin_x: usize, origin_y: usize) -> LayoutRect {
    crumb_rect_from_origin(origin_x, origin_y, FILE_CRUMB_INDEX)
}
