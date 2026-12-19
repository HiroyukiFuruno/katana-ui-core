use super::{
    BLOCK_COUNT, Block, CHIP_GAP, CHIP_HEIGHT, CHIP_WIDTH, CHIP_X, CHIP_Y, Canvas,
    DRAG_LABEL_X_OFFSET, DRAG_LABEL_Y_OFFSET, GROUP_HEIGHT, GROUP_WIDTH, GROUP_X, GROUP_Y,
    LABEL_COUNT, LABEL_X_OFFSET, LABEL_Y_OFFSET, OVERFLOW_WIDTH, OVERFLOW_X, REORDER_HEIGHT,
    REORDER_WIDTH, REORDER_X, REORDER_Y, Rect, SCROLL_THUMB_WIDTH, SCROLL_TRACK_HEIGHT,
    SCROLL_TRACK_WIDTH, SCROLL_TRACK_X, SCROLL_TRACK_Y, SECOND_ROW_Y, STATUS_HEIGHT,
    STATUS_TEXT_Y_OFFSET, STATUS_WIDTH, STATUS_X, STATUS_Y, SURFACE_TOKEN_HEIGHT,
    SURFACE_TOKEN_WIDTH, SURFACE_TOKEN_X, SURFACE_TOKEN_Y, ScenarioContext, TOKEN_TEXT_Y_OFFSET,
    TextRenderer, TextSpec, VisualPalette, chip_block, common, group_fill, m, overflow_fill,
    overflow_label, reorder_fill, scroll_thumb_fill, state_label,
};

pub(in super::super) fn chip_group(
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
        "Chip group",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    [
        group_surface(palette),
        chip_block(palette, scenario, m::PX_0, CHIP_Y),
        chip_block(palette, scenario, m::PX_1, CHIP_Y),
        chip_block(palette, scenario, m::PX_2, SECOND_ROW_Y),
        overflow_chip(palette, scenario),
        scroll_track(palette),
        scroll_thumb(palette, scenario),
        reorder_handle(palette, scenario),
        surface_token(palette),
        status_panel(palette),
    ]
}

pub(super) fn group_surface(palette: &VisualPalette) -> Block {
    Block::outlined(
        GROUP_X,
        GROUP_Y,
        GROUP_WIDTH,
        GROUP_HEIGHT,
        group_fill(palette),
    )
}

pub(super) fn overflow_chip(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        OVERFLOW_X,
        CHIP_Y,
        OVERFLOW_WIDTH,
        CHIP_HEIGHT,
        overflow_fill(palette, scenario),
    )
}

pub(super) fn scroll_track(palette: &VisualPalette) -> Block {
    Block::new(
        SCROLL_TRACK_X,
        SCROLL_TRACK_Y,
        SCROLL_TRACK_WIDTH,
        SCROLL_TRACK_HEIGHT,
        palette.border,
    )
}

pub(super) fn scroll_thumb(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::new(
        SCROLL_TRACK_X,
        SCROLL_TRACK_Y,
        SCROLL_THUMB_WIDTH,
        SCROLL_TRACK_HEIGHT,
        scroll_thumb_fill(palette, scenario),
    )
}

pub(super) fn reorder_handle(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::new(
        REORDER_X,
        REORDER_Y,
        REORDER_WIDTH,
        REORDER_HEIGHT,
        reorder_fill(palette, scenario),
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
        chip_label(palette, m::PX_0, CHIP_Y, "lint"),
        chip_label(palette, m::PX_1, CHIP_Y, "format"),
        chip_label(palette, m::PX_2, SECOND_ROW_Y, "docs"),
        TextSpec::new(
            OVERFLOW_X + LABEL_X_OFFSET,
            CHIP_Y + LABEL_Y_OFFSET,
            m::FONT_7,
            palette.text,
            overflow_label(scenario),
        ),
        TextSpec::new(
            GROUP_X + LABEL_X_OFFSET,
            GROUP_Y + LABEL_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            "wrap / overflow",
        ),
        TextSpec::new(
            SURFACE_TOKEN_X + LABEL_X_OFFSET,
            SURFACE_TOKEN_Y + TOKEN_TEXT_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            "surface token",
        ),
        TextSpec::new(
            STATUS_X + LABEL_X_OFFSET,
            STATUS_Y + STATUS_TEXT_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            state_label(scenario),
        ),
        TextSpec::new(
            GROUP_X + DRAG_LABEL_X_OFFSET,
            GROUP_Y + DRAG_LABEL_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            "drag",
        ),
    ]
}

pub(super) fn chip_label(
    palette: &VisualPalette,
    index: usize,
    y: usize,
    label: &'static str,
) -> TextSpec {
    TextSpec::new(
        CHIP_X + ((CHIP_WIDTH + CHIP_GAP) * index) + LABEL_X_OFFSET,
        y + LABEL_Y_OFFSET,
        m::FONT_7,
        palette.text,
        label,
    )
}
