use super::{
    Block, CONTRACT_BLOCK_COUNT, CONTRACT_LABEL_COUNT, CONTROL_BLOCK_COUNT, CONTROL_LABEL_COUNT,
    COUNT_WIDTH, COUNT_X, Canvas, FIELD_HEIGHT, INPUT_BLOCK_COUNT, INPUT_LABEL_COUNT, OPTION_Y,
    QUERY_WIDTH, QUERY_X, QUERY_Y, REPLACE_WIDTH, REPLACE_X, Rect, SEARCH_CONTROL_X,
    SEARCH_CONTROL_Y, STRIP_HEIGHT, STRIP_WIDTH, SURFACE_TOKEN_HEIGHT, SURFACE_TOKEN_WIDTH,
    SURFACE_TOKEN_X, SURFACE_TOKEN_Y, ScenarioContext, TextRenderer, TextSpec, VisualPalette,
    common, count_fill, label_contract, m, nav_block, nav_label, option_block, option_label,
    query_caret, query_fill, query_label_spec, replace_fill, replace_label_spec, result_label_spec,
    status_block,
};

pub(in super::super) fn search_control_strip(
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
        "Search control strip",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
}

pub(super) fn blocks(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Vec<Block> {
    let mut blocks = search_input_blocks(palette, scenario).to_vec();
    blocks.extend(control_blocks(palette, scenario));
    blocks.extend(contract_blocks(palette));
    blocks
}

pub(super) fn search_input_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; INPUT_BLOCK_COUNT] {
    [
        strip_frame(palette),
        query_block(palette, scenario),
        count_block(palette, scenario),
    ]
}

pub(super) fn control_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; CONTROL_BLOCK_COUNT] {
    [
        nav_block(palette, scenario, m::PX_0),
        nav_block(palette, scenario, m::PX_1),
        option_block(palette, scenario, m::PX_0),
        option_block(palette, scenario, m::PX_1),
        option_block(palette, scenario, m::PX_2),
        replace_block(palette, scenario),
    ]
}

pub(super) fn contract_blocks(palette: &VisualPalette) -> [Block; CONTRACT_BLOCK_COUNT] {
    [
        surface_token_block(palette),
        status_block(palette),
        query_caret(palette),
    ]
}

pub(super) fn labels(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Vec<TextSpec> {
    let mut labels = input_labels(palette, scenario).to_vec();
    labels.extend(control_labels(palette, scenario));
    labels.extend(contract_labels(palette, scenario));
    labels
}

pub(super) fn input_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; INPUT_LABEL_COUNT] {
    [
        query_label_spec(palette, scenario),
        result_label_spec(palette, scenario),
    ]
}

pub(super) fn control_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; CONTROL_LABEL_COUNT] {
    [
        nav_label(palette, m::PX_0, "<"),
        nav_label(palette, m::PX_1, ">"),
        option_label(palette, m::PX_0, "Aa"),
        option_label(palette, m::PX_1, "W"),
        option_label(palette, m::PX_2, ".*"),
        replace_label_spec(palette, scenario),
    ]
}

pub(super) fn contract_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; CONTRACT_LABEL_COUNT] {
    [
        label_contract::surface_token_label(palette),
        label_contract::status_label_spec(palette, scenario),
    ]
}

pub(super) fn strip_frame(palette: &VisualPalette) -> Block {
    Block::outlined(
        SEARCH_CONTROL_X,
        SEARCH_CONTROL_Y,
        STRIP_WIDTH,
        STRIP_HEIGHT,
        palette.panel,
    )
}

pub(super) fn query_block(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        QUERY_X,
        QUERY_Y,
        QUERY_WIDTH,
        FIELD_HEIGHT,
        query_fill(palette, scenario),
    )
}

pub(super) fn count_block(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        COUNT_X,
        QUERY_Y,
        COUNT_WIDTH,
        FIELD_HEIGHT,
        count_fill(palette, scenario),
    )
}

pub(super) fn replace_block(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        REPLACE_X,
        OPTION_Y,
        REPLACE_WIDTH,
        FIELD_HEIGHT,
        replace_fill(palette, scenario),
    )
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
