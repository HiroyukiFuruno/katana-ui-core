use super::{
    Block, COLUMN_ALIGN_PRESET_INDEX, COLUMN_BLOCK_COUNT, COLUMN_ITEM_X, COLUMN_LABEL_COUNT,
    COLUMN_OVERFLOW_PRESET_INDEX, COLUMN_PAGE, COLUMN_THEME_PRESET_INDEX, Canvas, ITEM_GAP,
    ITEM_HEIGHT, ITEM_WIDTH, LABEL_X, Rect, STATUS_LABEL_COUNT, ScenarioContext, TALL_ITEM_HEIGHT,
    TRACK_HEIGHT, TRACK_WIDTH, TRACK_X, TRACK_Y, TextRenderer, TextSpec, VisualPalette, common,
    draw_status, m,
};

pub(in super::super) fn column(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let accent = if scenario.screen_state.live.layout.is_page(COLUMN_PAGE)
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
        "Column layout",
        &column_blocks(palette, scenario, accent),
        &column_labels(palette, scenario),
    );
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn column_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    accent: u32,
) -> [Block; COLUMN_BLOCK_COUNT] {
    let item_height = if scenario.preset_index == COLUMN_OVERFLOW_PRESET_INDEX {
        TALL_ITEM_HEIGHT
    } else {
        ITEM_HEIGHT
    };
    let gap = if scenario.preset_index == COLUMN_THEME_PRESET_INDEX {
        m::PX_14
    } else {
        ITEM_GAP
    };
    [
        Block::outlined(
            TRACK_X,
            TRACK_Y,
            TRACK_WIDTH,
            TRACK_HEIGHT + m::PX_34,
            palette.surface,
        ),
        Block::new(
            COLUMN_ITEM_X,
            TRACK_Y + m::PX_8,
            ITEM_WIDTH,
            item_height,
            accent,
        ),
        Block::new(
            COLUMN_ITEM_X,
            TRACK_Y + m::PX_8 + item_height + gap,
            ITEM_WIDTH,
            ITEM_HEIGHT,
            palette.panel,
        ),
        Block::new(
            column_item_x_for_preset(scenario),
            TRACK_Y + m::PX_8 + item_height + gap + ITEM_HEIGHT + gap,
            ITEM_WIDTH,
            ITEM_HEIGHT,
            common::TOKEN,
        ),
        Block::new(
            TRACK_X,
            TRACK_Y + TRACK_HEIGHT + m::PX_28,
            TRACK_WIDTH,
            m::PX_4,
            common::WARN,
        ),
    ]
}

pub(super) fn column_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; COLUMN_LABEL_COUNT] {
    [
        TextSpec::new(
            LABEL_X,
            m::PX_42,
            m::FONT_9,
            palette.text,
            column_preset_label(scenario),
        ),
        TextSpec::new(
            LABEL_X,
            m::PX_58,
            m::FONT_8,
            palette.muted,
            "vertical order",
        ),
        TextSpec::new(
            LABEL_X,
            m::PX_74,
            m::FONT_8,
            palette.muted,
            "state/action via settings",
        ),
        TextSpec::new(m::PX_52, m::PX_48, m::FONT_8, palette.background, "A"),
    ]
}

pub(super) fn column_item_x_for_preset(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == COLUMN_ALIGN_PRESET_INDEX {
        return COLUMN_ITEM_X + m::PX_24;
    }
    COLUMN_ITEM_X
}

pub(super) fn column_preset_label(scenario: ScenarioContext<'_>) -> &'static str {
    match scenario.preset_index {
        COLUMN_ALIGN_PRESET_INDEX => "align=center",
        COLUMN_OVERFLOW_PRESET_INDEX => "overflow=clip",
        COLUMN_THEME_PRESET_INDEX => "theme gap=14",
        _ => "axis=column gap=8",
    }
}

pub(super) fn status_labels(scenario: ScenarioContext<'_>) -> [&'static str; STATUS_LABEL_COUNT] {
    if scenario.screen_state.live.layout.is_page(COLUMN_PAGE) {
        return [
            scenario.screen_state.last_action,
            scenario.screen_state.last_event,
            scenario.screen_state.state_label,
        ];
    }
    if scenario.screen_state.has_settings_override() {
        return ["action layout", "event changed", "state override"];
    }
    ["action ready", "event ready", "state idle"]
}
