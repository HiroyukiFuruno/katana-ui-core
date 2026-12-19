use super::{
    Block, CONTROL_BLOCK_COUNT, CONTROL_HEIGHT, CONTROL_WIDTH, CONTROL_X, CONTROL_Y, Canvas,
    DIRTY_HEIGHT, DIRTY_WIDTH, DIRTY_X, DIRTY_Y, FIELD_TEXT_Y_OFFSET, FIELD_X, FIELD_Y,
    LABEL_COUNT, LAYOUT_BLOCK_COUNT, LIST_HEIGHT, LIST_WIDTH, QUERY_HEIGHT, QUERY_WIDTH, QUERY_X,
    QUERY_Y, Rect, SECTION_X, SECTION_Y, SETTINGS_X, SETTINGS_Y, STATUS_HEIGHT, STATUS_WIDTH,
    STATUS_X, STATUS_Y, SURFACE_TOKEN_HEIGHT, SURFACE_TOKEN_WIDTH, SURFACE_TOKEN_X,
    SURFACE_TOKEN_Y, ScenarioContext, TEXT_X_OFFSET, TOKEN_TEXT_Y_OFFSET, TextRenderer, TextSpec,
    VisualPalette, common, control_fill, dirty_contract_spec, dirty_marker_fill, field_label, m,
    query_fill, section_block, section_label, status_spec,
};

pub(in super::super) fn settings_list(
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
        "Settings list",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
}

pub(super) fn blocks(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Vec<Block> {
    let mut blocks = layout_blocks(palette, scenario).to_vec();
    blocks.extend(control_blocks(palette, scenario));
    blocks
}

pub(super) fn layout_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; LAYOUT_BLOCK_COUNT] {
    [
        Block::outlined(
            SETTINGS_X,
            SETTINGS_Y,
            LIST_WIDTH,
            LIST_HEIGHT,
            palette.surface,
        ),
        Block::outlined(
            QUERY_X,
            QUERY_Y,
            QUERY_WIDTH,
            QUERY_HEIGHT,
            query_fill(palette, scenario),
        ),
        section_block(palette, scenario, m::PX_0),
        section_block(palette, scenario, m::PX_1),
        section_block(palette, scenario, m::PX_2),
    ]
}

pub(super) fn control_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; CONTROL_BLOCK_COUNT] {
    [
        Block::outlined(
            CONTROL_X,
            CONTROL_Y,
            CONTROL_WIDTH,
            CONTROL_HEIGHT,
            control_fill(palette, scenario),
        ),
        Block::new(
            DIRTY_X,
            DIRTY_Y,
            DIRTY_WIDTH,
            DIRTY_HEIGHT,
            dirty_marker_fill(scenario),
        ),
        Block::outlined(
            SURFACE_TOKEN_X,
            SURFACE_TOKEN_Y,
            SURFACE_TOKEN_WIDTH,
            SURFACE_TOKEN_HEIGHT,
            palette.surface,
        ),
        Block::outlined(
            STATUS_X,
            STATUS_Y,
            STATUS_WIDTH,
            STATUS_HEIGHT,
            palette.panel,
        ),
        Block::new(
            CONTROL_X + m::PX_6,
            CONTROL_Y + m::PX_8,
            m::PX_30,
            m::PX_6,
            palette.background,
        ),
    ]
}

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    [
        query_spec(palette),
        section_spec(palette, scenario),
        field_spec(palette, scenario),
        control_spec(palette),
        surface_token_spec(palette),
        status_spec(palette, scenario),
        dirty_contract_spec(palette),
    ]
}

pub(super) fn query_spec(palette: &VisualPalette) -> TextSpec {
    TextSpec::new(
        QUERY_X + TEXT_X_OFFSET,
        QUERY_Y + FIELD_TEXT_Y_OFFSET,
        m::FONT_7,
        palette.muted,
        "settings query",
    )
}

pub(super) fn section_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    TextSpec::new(
        SECTION_X + TEXT_X_OFFSET,
        SECTION_Y + FIELD_TEXT_Y_OFFSET,
        m::FONT_8,
        palette.text,
        section_label(scenario),
    )
}

pub(super) fn field_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    TextSpec::new(
        FIELD_X,
        FIELD_Y,
        m::FONT_7,
        palette.text,
        field_label(scenario),
    )
}

pub(super) fn control_spec(palette: &VisualPalette) -> TextSpec {
    TextSpec::new(
        CONTROL_X + TEXT_X_OFFSET,
        CONTROL_Y + FIELD_TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
        "edit",
    )
}

pub(super) fn surface_token_spec(palette: &VisualPalette) -> TextSpec {
    TextSpec::new(
        SURFACE_TOKEN_X + TEXT_X_OFFSET,
        SURFACE_TOKEN_Y + TOKEN_TEXT_Y_OFFSET,
        m::FONT_7,
        palette.muted,
        "surface token",
    )
}
