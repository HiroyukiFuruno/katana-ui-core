use super::{
    ACTION_HEIGHT, ACTION_WIDTH, ACTION_X, ARRAY_EDITOR_X, ARRAY_EDITOR_Y, BLOCK_COUNT, Block,
    Canvas, EDITOR_HEIGHT, EDITOR_WIDTH, LABEL_COUNT, REMOVE_ACTION_Y, REORDER_ACTION_Y, ROW_GAP,
    ROW_HEIGHT, ROW_WIDTH, ROW_X, ROW_Y, Rect, STATUS_HEIGHT, STATUS_WIDTH, STATUS_X, STATUS_Y,
    SURFACE_TOKEN_HEIGHT, SURFACE_TOKEN_WIDTH, SURFACE_TOKEN_X, SURFACE_TOKEN_Y, ScenarioContext,
    TEXT_X_OFFSET, TEXT_Y_OFFSET, TOKEN_TEXT_Y_OFFSET, TextRenderer, TextSpec, VisualPalette,
    common, control_fill, drag_block, m, reorder_fill, row_fill, row_label, status_label,
};

pub(in super::super) fn dynamic_array_editor(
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
        "Dynamic array",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    [
        editor_frame_block(palette),
        row_block(palette, scenario, m::PX_0),
        row_block(palette, scenario, m::PX_1),
        row_block(palette, scenario, m::PX_2),
        drag_block(palette, scenario, m::PX_0),
        drag_block(palette, scenario, m::PX_1),
        drag_block(palette, scenario, m::PX_2),
        action_block(ROW_Y, control_fill(palette, scenario)),
        action_block(REMOVE_ACTION_Y, control_fill(palette, scenario)),
        action_block(REORDER_ACTION_Y, reorder_fill(palette, scenario)),
        surface_token_block(palette),
        status_block(palette),
        action_emphasis_block(palette),
    ]
}

pub(super) fn editor_frame_block(palette: &VisualPalette) -> Block {
    Block::outlined(
        ARRAY_EDITOR_X,
        ARRAY_EDITOR_Y,
        EDITOR_WIDTH,
        EDITOR_HEIGHT,
        palette.panel,
    )
}

pub(super) fn action_block(y: usize, fill: u32) -> Block {
    Block::outlined(ACTION_X, y, ACTION_WIDTH, ACTION_HEIGHT, fill)
}

pub(super) fn surface_token_block(palette: &VisualPalette) -> Block {
    Block::outlined(
        SURFACE_TOKEN_X,
        SURFACE_TOKEN_Y,
        SURFACE_TOKEN_WIDTH,
        SURFACE_TOKEN_HEIGHT,
        palette.surface,
    )
}

pub(super) fn status_block(palette: &VisualPalette) -> Block {
    Block::outlined(
        STATUS_X,
        STATUS_Y,
        STATUS_WIDTH,
        STATUS_HEIGHT,
        palette.panel,
    )
}

pub(super) fn action_emphasis_block(palette: &VisualPalette) -> Block {
    Block::new(
        ACTION_X + m::PX_8,
        ROW_Y + m::PX_8,
        m::PX_42,
        m::PX_4,
        palette.accent,
    )
}

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    [
        row_text(palette, scenario, m::PX_0),
        row_text(palette, scenario, m::PX_1),
        row_text(palette, scenario, m::PX_2),
        TextSpec::new(
            ACTION_X + TEXT_X_OFFSET,
            ROW_Y + TEXT_Y_OFFSET,
            m::FONT_7,
            palette.text,
            "add",
        ),
        TextSpec::new(
            ACTION_X + TEXT_X_OFFSET,
            REMOVE_ACTION_Y + TEXT_Y_OFFSET,
            m::FONT_7,
            palette.text,
            "remove",
        ),
        TextSpec::new(
            ACTION_X + TEXT_X_OFFSET,
            REORDER_ACTION_Y + TEXT_Y_OFFSET,
            m::FONT_7,
            palette.text,
            "move",
        ),
        TextSpec::new(
            SURFACE_TOKEN_X + TEXT_X_OFFSET,
            SURFACE_TOKEN_Y + TOKEN_TEXT_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            "surface token",
        ),
        TextSpec::new(
            STATUS_X + TEXT_X_OFFSET,
            STATUS_Y + TEXT_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            status_label(scenario),
        ),
        TextSpec::new(
            ARRAY_EDITOR_X + TEXT_X_OFFSET,
            ARRAY_EDITOR_Y + m::PX_8,
            m::FONT_7,
            palette.muted,
            "array editor contract",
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
        row_y(row) + TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
        row_label(scenario, row),
    )
}

pub(super) fn row_y(row: usize) -> usize {
    ROW_Y + (ROW_GAP * row)
}
