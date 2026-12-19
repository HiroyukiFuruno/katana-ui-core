use super::{
    Block, COUNT_X, FIELD_HEIGHT, NAV_GAP, NAV_WIDTH, NAV_X, OPTION_GAP, OPTION_WIDTH, OPTION_X,
    OPTION_Y, QUERY_WIDTH, QUERY_X, QUERY_Y, REPLACE_X, STATUS_HEIGHT, STATUS_WIDTH, STATUS_X,
    STATUS_Y, ScenarioContext, TEXT_X_OFFSET, TEXT_Y_OFFSET, TextSpec, VisualPalette, m,
    navigation_fill, option_fill, query_label, replace_label, result_label,
};

pub(super) fn status_block(palette: &VisualPalette) -> Block {
    Block::outlined(
        STATUS_X,
        STATUS_Y,
        STATUS_WIDTH,
        STATUS_HEIGHT,
        palette.panel,
    )
}

pub(super) fn query_caret(palette: &VisualPalette) -> Block {
    Block::new(
        QUERY_X + QUERY_WIDTH - m::PX_10,
        QUERY_Y + m::PX_6,
        m::PX_2,
        m::PX_12,
        palette.accent,
    )
}

pub(super) fn query_label_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    TextSpec::new(
        QUERY_X + TEXT_X_OFFSET,
        QUERY_Y + TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
        query_label(scenario),
    )
}

pub(super) fn result_label_spec(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> TextSpec {
    TextSpec::new(
        COUNT_X + m::PX_6,
        QUERY_Y + TEXT_Y_OFFSET,
        m::FONT_7,
        palette.muted,
        result_label(scenario),
    )
}

pub(super) fn nav_label(palette: &VisualPalette, index: usize, label: &'static str) -> TextSpec {
    TextSpec::new(
        NAV_X + (NAV_GAP * index) + m::PX_8,
        QUERY_Y + TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
        label,
    )
}

pub(super) fn option_label(palette: &VisualPalette, index: usize, label: &'static str) -> TextSpec {
    TextSpec::new(
        OPTION_X + (OPTION_GAP * index) + TEXT_X_OFFSET,
        OPTION_Y + TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
        label,
    )
}

pub(super) fn replace_label_spec(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> TextSpec {
    TextSpec::new(
        REPLACE_X + TEXT_X_OFFSET,
        OPTION_Y + TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
        replace_label(scenario),
    )
}

pub(super) fn nav_block(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    index: usize,
) -> Block {
    Block::outlined(
        NAV_X + (NAV_GAP * index),
        QUERY_Y,
        NAV_WIDTH,
        FIELD_HEIGHT,
        navigation_fill(palette, scenario),
    )
}

pub(super) fn option_block(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    index: usize,
) -> Block {
    Block::outlined(
        OPTION_X + (OPTION_GAP * index),
        OPTION_Y,
        OPTION_WIDTH,
        FIELD_HEIGHT,
        option_fill(palette, scenario),
    )
}
