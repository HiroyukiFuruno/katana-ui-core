use super::{
    Block, CELL_HEIGHT, CELL_WIDTH, CELL_X, CELL_Y, Canvas, DEFAULT_GAP, GRID_BLOCK_COUNT,
    GRID_LABEL_COUNT, GRID_OVERFLOW_PRESET_INDEX, GRID_PAGE, GRID_SPAN_PRESET_INDEX,
    GRID_THEME_PRESET_INDEX, LABEL_X, Rect, STAGE_HEIGHT, STAGE_WIDTH, STAGE_X, STAGE_Y,
    ScenarioContext, THEME_GAP, TextRenderer, TextSpec, VisualPalette, common, draw_status, m,
};

pub(in super::super) fn grid(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let accent = if scenario.screen_state.live.layout.is_page(GRID_PAGE)
        || scenario.screen_state.has_settings_override()
    {
        common::SUCCESS
    } else {
        palette.accent
    };
    common::preview(
        canvas,
        text,
        palette,
        Rect::new(x, y, m::PX_0, m::PX_0),
        "Grid layout",
        &grid_blocks(palette, scenario, accent),
        &grid_labels(palette, scenario),
    );
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn grid_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    accent: u32,
) -> [Block; GRID_BLOCK_COUNT] {
    let gap = grid_gap(scenario);
    [
        Block::outlined(STAGE_X, STAGE_Y, STAGE_WIDTH, STAGE_HEIGHT, palette.surface),
        Block::new(CELL_X, CELL_Y, CELL_WIDTH, CELL_HEIGHT, accent),
        Block::new(
            cell_x(1, gap),
            CELL_Y,
            second_cell_width(scenario, gap),
            CELL_HEIGHT,
            palette.panel,
        ),
        Block::new(
            cell_x(2, gap),
            CELL_Y,
            CELL_WIDTH,
            CELL_HEIGHT,
            common::TOKEN,
        ),
        Block::new(
            CELL_X,
            CELL_Y + CELL_HEIGHT + gap,
            CELL_WIDTH,
            CELL_HEIGHT,
            palette.panel,
        ),
        Block::new(
            cell_x(1, gap),
            CELL_Y + CELL_HEIGHT + gap,
            CELL_WIDTH,
            CELL_HEIGHT,
            common::WARN,
        ),
        Block::new(
            cell_x(2, gap),
            CELL_Y + CELL_HEIGHT + gap,
            CELL_WIDTH,
            CELL_HEIGHT,
            overflow_cell_color(scenario, palette),
        ),
        Block::new(
            STAGE_X + STAGE_WIDTH - m::PX_28,
            STAGE_Y + m::PX_12,
            overflow_marker_width(scenario),
            STAGE_HEIGHT - m::PX_24,
            common::DANGER,
        ),
    ]
}

pub(super) fn grid_gap(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == GRID_THEME_PRESET_INDEX {
        THEME_GAP
    } else {
        DEFAULT_GAP
    }
}

pub(super) fn grid_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; GRID_LABEL_COUNT] {
    [
        TextSpec::new(
            LABEL_X,
            m::PX_42,
            m::FONT_9,
            palette.text,
            grid_preset_label(scenario),
        ),
        TextSpec::new(LABEL_X, m::PX_58, m::FONT_8, palette.muted, "2 x 3 cells"),
        TextSpec::new(
            LABEL_X,
            m::PX_74,
            m::FONT_8,
            palette.muted,
            "state/action via settings",
        ),
        TextSpec::new(m::PX_48, m::PX_56, m::FONT_8, palette.background, "1"),
    ]
}

pub(super) fn cell_x(column: usize, gap: usize) -> usize {
    CELL_X + column * (CELL_WIDTH + gap)
}

pub(super) fn second_cell_width(scenario: ScenarioContext<'_>, gap: usize) -> usize {
    if scenario.preset_index == GRID_SPAN_PRESET_INDEX {
        return CELL_WIDTH * 2 + gap;
    }
    CELL_WIDTH
}

pub(super) fn overflow_cell_color(scenario: ScenarioContext<'_>, palette: &VisualPalette) -> u32 {
    if scenario.preset_index == GRID_OVERFLOW_PRESET_INDEX {
        return common::DANGER;
    }
    palette.panel
}

pub(super) fn overflow_marker_width(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == GRID_OVERFLOW_PRESET_INDEX {
        return m::PX_18;
    }
    m::PX_6
}

pub(super) fn grid_preset_label(scenario: ScenarioContext<'_>) -> &'static str {
    match scenario.preset_index {
        GRID_SPAN_PRESET_INDEX => "span 2 columns",
        GRID_OVERFLOW_PRESET_INDEX => "overflow marker",
        GRID_THEME_PRESET_INDEX => "theme gap=14",
        _ => "grid 2x3",
    }
}
