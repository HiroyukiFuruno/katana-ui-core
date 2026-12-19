use super::{
    Block, CONTENT_X, ROW_GAP, ROW_HEIGHT, ROW_WIDTH, ROW_X, ROW_Y, SCROLL_CONTENT_BLOCK_COUNT,
    SECOND_CONTENT_ROW_INDEX, ScenarioContext, THEME_ROW_GAP, THEME_SCROLL_PRESET_INDEX,
    THIRD_CONTENT_ROW_INDEX, VIEWPORT_HEIGHT, VIEWPORT_Y, VisualPalette, common, m,
    scroll_offset_for,
};

pub(super) fn scroll_content_blocks(
    _palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    accent: u32,
) -> [Block; SCROLL_CONTENT_BLOCK_COUNT] {
    let gap = row_gap_for(scenario);
    let offset = scroll_offset_for(scenario);
    [
        Block::new(
            ROW_X,
            ROW_Y.saturating_sub(offset),
            ROW_WIDTH,
            ROW_HEIGHT,
            accent,
        ),
        Block::new(
            ROW_X,
            (ROW_Y + ROW_HEIGHT + gap).saturating_sub(offset),
            ROW_WIDTH,
            ROW_HEIGHT,
            common::SUCCESS,
        ),
        Block::new(
            ROW_X,
            (ROW_Y + (ROW_HEIGHT + gap) * SECOND_CONTENT_ROW_INDEX).saturating_sub(offset),
            ROW_WIDTH,
            ROW_HEIGHT,
            common::TOKEN,
        ),
        Block::new(
            ROW_X,
            (ROW_Y + (ROW_HEIGHT + gap) * THIRD_CONTENT_ROW_INDEX).saturating_sub(offset),
            ROW_WIDTH,
            ROW_HEIGHT,
            common::WARN,
        ),
        Block::new(
            CONTENT_X,
            VIEWPORT_Y + VIEWPORT_HEIGHT - m::PX_10,
            theme_marker_width(scenario),
            m::PX_4,
            common::DANGER,
        ),
    ]
}

pub(super) fn row_gap_for(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == THEME_SCROLL_PRESET_INDEX {
        return THEME_ROW_GAP;
    }
    ROW_GAP
}

pub(in super::super) fn theme_marker_width(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == THEME_SCROLL_PRESET_INDEX {
        return m::PX_42;
    }
    m::PX_16
}
