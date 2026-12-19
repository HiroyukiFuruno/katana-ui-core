use super::{
    BLOCK_COUNT, Block, Canvas, DIAGNOSTICS_X, DIAGNOSTICS_Y, HEADER_HEIGHT, HEADER_LABEL_X,
    HEADER_LABEL_Y, LABEL_COUNT, LIST_HEIGHT, LIST_WIDTH, PREVIEW_HEIGHT, PREVIEW_WIDTH, PREVIEW_X,
    PREVIEW_Y, RANGE_HEIGHT, RANGE_X, RANGE_Y, ROW_COUNT, ROW_GAP, ROW_HEIGHT, ROW_TEXT_Y_OFFSET,
    ROW_WIDTH, ROW_X, ROW_Y, Rect, STATUS_HEIGHT, STATUS_TEXT_Y_OFFSET, STATUS_WIDTH, STATUS_X,
    STATUS_Y, SURFACE_TOKEN_HEIGHT, SURFACE_TOKEN_WIDTH, SURFACE_TOKEN_X, SURFACE_TOKEN_Y,
    ScenarioContext, TEXT_X_OFFSET, TOKEN_TEXT_Y_OFFSET, TextRenderer, TextSpec, VisualPalette,
    common, header_label, m, preview_fill, range_width, row_fill, row_label, severity_block,
    status_label,
};

pub(in super::super) fn diagnostics_list(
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
        "Diagnostics list",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    [
        list_surface(palette),
        header_surface(palette),
        row_block(palette, scenario, m::PX_0),
        row_block(palette, scenario, m::PX_1),
        row_block(palette, scenario, m::PX_2),
        severity_block(scenario, m::PX_0),
        severity_block(scenario, m::PX_1),
        severity_block(scenario, m::PX_2),
        preview_panel(palette, scenario),
        range_indicator(palette, scenario),
        surface_token(palette),
        status_panel(palette),
    ]
}

pub(super) fn list_surface(palette: &VisualPalette) -> Block {
    Block::outlined(
        DIAGNOSTICS_X,
        DIAGNOSTICS_Y,
        LIST_WIDTH,
        LIST_HEIGHT,
        palette.surface,
    )
}

pub(super) fn header_surface(palette: &VisualPalette) -> Block {
    Block::new(
        DIAGNOSTICS_X,
        DIAGNOSTICS_Y,
        LIST_WIDTH,
        HEADER_HEIGHT,
        palette.panel,
    )
}

pub(super) fn preview_panel(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        PREVIEW_X,
        PREVIEW_Y,
        PREVIEW_WIDTH,
        PREVIEW_HEIGHT,
        preview_fill(palette, scenario),
    )
}

pub(super) fn range_indicator(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::new(
        RANGE_X,
        RANGE_Y,
        range_width(scenario),
        RANGE_HEIGHT,
        palette.accent,
    )
}

pub(super) fn surface_token(palette: &VisualPalette) -> Block {
    Block::outlined(
        SURFACE_TOKEN_X,
        SURFACE_TOKEN_Y,
        SURFACE_TOKEN_WIDTH,
        SURFACE_TOKEN_HEIGHT,
        palette.surface,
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

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    [
        TextSpec::new(
            HEADER_LABEL_X,
            HEADER_LABEL_Y,
            m::FONT_8,
            palette.text,
            header_label(scenario),
        ),
        row_text(palette, scenario, m::PX_0),
        row_text(palette, scenario, m::PX_1),
        row_text(palette, scenario, m::PX_2),
        TextSpec::new(
            SURFACE_TOKEN_X + TEXT_X_OFFSET,
            SURFACE_TOKEN_Y + TOKEN_TEXT_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            "surface token",
        ),
        TextSpec::new(
            STATUS_X + TEXT_X_OFFSET,
            STATUS_Y + STATUS_TEXT_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            status_label(scenario),
        ),
        TextSpec::new(
            PREVIEW_X + m::PX_6,
            PREVIEW_Y + m::PX_8,
            m::FONT_7,
            palette.text,
            "fix",
        ),
    ]
}

pub(super) fn row_block(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    row: usize,
) -> Block {
    Block::outlined(
        ROW_X,
        row_y(row),
        ROW_WIDTH,
        ROW_HEIGHT,
        row_fill(palette, scenario, row),
    )
}

pub(super) fn row_text(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    row: usize,
) -> TextSpec {
    TextSpec::new(
        ROW_X + TEXT_X_OFFSET,
        row_y(row) + ROW_TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
        row_label(scenario, row),
    )
}

pub(super) fn row_y(row: usize) -> usize {
    ROW_Y + (ROW_GAP * row.min(ROW_COUNT - m::PX_1))
}
