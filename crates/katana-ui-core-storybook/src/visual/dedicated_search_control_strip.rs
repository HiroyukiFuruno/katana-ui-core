use super::canvas::Canvas;
use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};
use super::dedicated_dod_metrics as m;
use super::dedicated_search_control_strip_style::{
    count_fill, navigation_fill, option_fill, query_fill, query_label, replace_fill, replace_label,
    result_label, status_label,
};
use super::palette::VisualPalette;
use super::render_context::ScenarioContext;
use super::text::TextRenderer;

#[path = "dedicated_search_control_strip_label_contract.rs"]
mod label_contract;

pub(super) const SEARCH_CONTROL_X: usize = 30;
pub(super) const SEARCH_CONTROL_Y: usize = 34;
const STRIP_WIDTH: usize = 300;
const STRIP_HEIGHT: usize = 86;
const QUERY_X: usize = 42;
const QUERY_Y: usize = 54;
const QUERY_WIDTH: usize = 120;
const FIELD_HEIGHT: usize = 22;
const COUNT_X: usize = 170;
const COUNT_WIDTH: usize = 42;
const NAV_X: usize = 220;
const NAV_WIDTH: usize = 26;
const NAV_GAP: usize = 30;
const OPTION_X: usize = 42;
const OPTION_Y: usize = 88;
const OPTION_WIDTH: usize = 42;
const OPTION_GAP: usize = 48;
const REPLACE_X: usize = 194;
const REPLACE_WIDTH: usize = 92;
const STATUS_X: usize = 338;
const STATUS_Y: usize = 92;
const STATUS_WIDTH: usize = 140;
const STATUS_HEIGHT: usize = 20;
const SURFACE_TOKEN_X: usize = 338;
const SURFACE_TOKEN_Y: usize = 34;
const SURFACE_TOKEN_WIDTH: usize = 140;
const SURFACE_TOKEN_HEIGHT: usize = 18;
const TEXT_X_OFFSET: usize = 8;
const TEXT_Y_OFFSET: usize = 6;
const TOKEN_TEXT_Y_OFFSET: usize = 5;
const INPUT_BLOCK_COUNT: usize = 3;
const CONTROL_BLOCK_COUNT: usize = 6;
const CONTRACT_BLOCK_COUNT: usize = 3;
const INPUT_LABEL_COUNT: usize = 2;
const CONTROL_LABEL_COUNT: usize = 6;
const CONTRACT_LABEL_COUNT: usize = 2;

pub(super) fn search_control_strip(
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

fn blocks(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Vec<Block> {
    let mut blocks = search_input_blocks(palette, scenario).to_vec();
    blocks.extend(control_blocks(palette, scenario));
    blocks.extend(contract_blocks(palette));
    blocks
}

fn search_input_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; INPUT_BLOCK_COUNT] {
    [
        strip_frame(palette),
        query_block(palette, scenario),
        count_block(palette, scenario),
    ]
}

fn control_blocks(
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

fn contract_blocks(palette: &VisualPalette) -> [Block; CONTRACT_BLOCK_COUNT] {
    [
        surface_token_block(palette),
        status_block(palette),
        query_caret(palette),
    ]
}

fn labels(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Vec<TextSpec> {
    let mut labels = input_labels(palette, scenario).to_vec();
    labels.extend(control_labels(palette, scenario));
    labels.extend(contract_labels(palette, scenario));
    labels
}

fn input_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; INPUT_LABEL_COUNT] {
    [
        query_label_spec(palette, scenario),
        result_label_spec(palette, scenario),
    ]
}

fn control_labels(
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

fn contract_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; CONTRACT_LABEL_COUNT] {
    [
        label_contract::surface_token_label(palette),
        label_contract::status_label_spec(palette, scenario),
    ]
}

fn strip_frame(palette: &VisualPalette) -> Block {
    Block::outlined(
        SEARCH_CONTROL_X,
        SEARCH_CONTROL_Y,
        STRIP_WIDTH,
        STRIP_HEIGHT,
        palette.panel,
    )
}

fn query_block(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        QUERY_X,
        QUERY_Y,
        QUERY_WIDTH,
        FIELD_HEIGHT,
        query_fill(palette, scenario),
    )
}

fn count_block(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        COUNT_X,
        QUERY_Y,
        COUNT_WIDTH,
        FIELD_HEIGHT,
        count_fill(palette, scenario),
    )
}

fn replace_block(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        REPLACE_X,
        OPTION_Y,
        REPLACE_WIDTH,
        FIELD_HEIGHT,
        replace_fill(palette, scenario),
    )
}

fn surface_token_block(palette: &VisualPalette) -> Block {
    Block::outlined(
        SURFACE_TOKEN_X,
        SURFACE_TOKEN_Y,
        SURFACE_TOKEN_WIDTH,
        SURFACE_TOKEN_HEIGHT,
        palette.surface,
    )
}

fn status_block(palette: &VisualPalette) -> Block {
    Block::outlined(
        STATUS_X,
        STATUS_Y,
        STATUS_WIDTH,
        STATUS_HEIGHT,
        palette.panel,
    )
}

fn query_caret(palette: &VisualPalette) -> Block {
    Block::new(
        QUERY_X + QUERY_WIDTH - m::PX_10,
        QUERY_Y + m::PX_6,
        m::PX_2,
        m::PX_12,
        palette.accent,
    )
}

fn query_label_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    TextSpec::new(
        QUERY_X + TEXT_X_OFFSET,
        QUERY_Y + TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
        query_label(scenario),
    )
}

fn result_label_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    TextSpec::new(
        COUNT_X + m::PX_6,
        QUERY_Y + TEXT_Y_OFFSET,
        m::FONT_7,
        palette.muted,
        result_label(scenario),
    )
}

fn nav_label(palette: &VisualPalette, index: usize, label: &'static str) -> TextSpec {
    TextSpec::new(
        NAV_X + (NAV_GAP * index) + m::PX_8,
        QUERY_Y + TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
        label,
    )
}

fn option_label(palette: &VisualPalette, index: usize, label: &'static str) -> TextSpec {
    TextSpec::new(
        OPTION_X + (OPTION_GAP * index) + TEXT_X_OFFSET,
        OPTION_Y + TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
        label,
    )
}

fn replace_label_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    TextSpec::new(
        REPLACE_X + TEXT_X_OFFSET,
        OPTION_Y + TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
        replace_label(scenario),
    )
}

fn nav_block(palette: &VisualPalette, scenario: ScenarioContext<'_>, index: usize) -> Block {
    Block::outlined(
        NAV_X + (NAV_GAP * index),
        QUERY_Y,
        NAV_WIDTH,
        FIELD_HEIGHT,
        navigation_fill(palette, scenario),
    )
}

fn option_block(palette: &VisualPalette, scenario: ScenarioContext<'_>, index: usize) -> Block {
    Block::outlined(
        OPTION_X + (OPTION_GAP * index),
        OPTION_Y,
        OPTION_WIDTH,
        FIELD_HEIGHT,
        option_fill(palette, scenario),
    )
}
