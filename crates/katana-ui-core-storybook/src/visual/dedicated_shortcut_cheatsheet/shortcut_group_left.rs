use super::{
    BLOCK_COUNT, Block, Canvas, FILTER_HEIGHT, FILTER_WIDTH, FILTER_X, FILTER_Y, GROUP_HEIGHT,
    GROUP_WIDTH, GROUP_Y, LABEL_COUNT, LEFT_GROUP_X, RAIL_WIDTH, RAIL_X, RIGHT_GROUP_X, ROW_HEIGHT,
    ROW_WIDTH, ROW_X_OFFSET, ROW_Y_OFFSET, Rect, SHORTCUT_STATUS_X, STATE_STATUS_X, STATUS_GAP,
    STATUS_LABEL_COUNT, STATUS_X, STATUS_Y, SURFACE_TOKEN_HEIGHT, SURFACE_TOKEN_WIDTH,
    SURFACE_TOKEN_X, SURFACE_TOKEN_Y, ScenarioContext, TextRenderer, TextSpec, VisualPalette,
    common, filter_fill, layout_label, layout_rail_fill, m, primary_row_fill, result_label,
    secondary_panel_fill, shortcut_content_labels, state_label,
};

pub(in super::super) fn shortcut_cheatsheet(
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
        "Shortcut cheatsheet",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    [
        filter_field(palette, scenario),
        surface_token(palette),
        left_group(palette),
        right_group(palette, scenario),
        left_row(palette, scenario),
        right_row(palette),
        layout_rail(palette, scenario),
    ]
}

pub(super) fn filter_field(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        FILTER_X,
        FILTER_Y,
        FILTER_WIDTH,
        FILTER_HEIGHT,
        filter_fill(palette, scenario),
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

pub(super) fn left_group(palette: &VisualPalette) -> Block {
    Block::outlined(
        LEFT_GROUP_X,
        GROUP_Y,
        GROUP_WIDTH,
        GROUP_HEIGHT,
        palette.panel,
    )
}

pub(super) fn right_group(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        RIGHT_GROUP_X,
        GROUP_Y,
        GROUP_WIDTH,
        GROUP_HEIGHT,
        secondary_panel_fill(palette, scenario),
    )
}

pub(super) fn left_row(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::new(
        LEFT_GROUP_X + ROW_X_OFFSET,
        GROUP_Y + ROW_Y_OFFSET,
        ROW_WIDTH,
        ROW_HEIGHT,
        primary_row_fill(palette, scenario),
    )
}

pub(super) fn right_row(palette: &VisualPalette) -> Block {
    Block::new(
        RIGHT_GROUP_X + ROW_X_OFFSET,
        GROUP_Y + ROW_Y_OFFSET,
        ROW_WIDTH,
        ROW_HEIGHT,
        palette.surface,
    )
}

pub(super) fn layout_rail(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::new(
        RAIL_X,
        GROUP_Y,
        RAIL_WIDTH,
        GROUP_HEIGHT,
        layout_rail_fill(palette, scenario),
    )
}

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    let [filter, token, editing, format, navigation, palette_command] =
        shortcut_content_labels(palette, scenario);
    let [layout, result, state, shortcut] = shortcut_status_labels(palette, scenario);
    [
        filter,
        token,
        editing,
        format,
        navigation,
        palette_command,
        layout,
        result,
        state,
        shortcut,
    ]
}

pub(super) fn shortcut_status_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; STATUS_LABEL_COUNT] {
    [
        TextSpec::new(
            STATUS_X,
            STATUS_Y,
            m::FONT_7,
            palette.muted,
            layout_label(scenario),
        ),
        TextSpec::new(
            STATUS_X + STATUS_GAP,
            STATUS_Y,
            m::FONT_7,
            palette.muted,
            result_label(scenario),
        ),
        TextSpec::new(
            STATE_STATUS_X,
            STATUS_Y,
            m::FONT_7,
            palette.muted,
            state_label(scenario),
        ),
        TextSpec::new(
            SHORTCUT_STATUS_X,
            STATUS_Y,
            m::FONT_7,
            palette.muted,
            "Cmd+F",
        ),
    ]
}
