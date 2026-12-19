use super::{
    Block, Canvas, DIVIDER_BLOCK_COUNT, DIVIDER_LABEL_COUNT, INSET_PRESET_INDEX, INSET_WIDTH,
    INSET_X, LABEL_X, LINE_HEIGHT, LINE_WIDTH, LINE_X, LINE_Y, Rect, STAGE_HEIGHT, STAGE_WIDTH,
    STAGE_X, STAGE_Y, STATUS_LABEL_COUNT, ScenarioContext, THEME_PRESET_INDEX, TextRenderer,
    TextSpec, VERTICAL_LINE_HEIGHT, VERTICAL_LINE_X, VERTICAL_PRESET_INDEX, VisualPalette, common,
    draw_status, m,
};

pub(in super::super) fn divider(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let line_color = if scenario.screen_state.has_settings_override() {
        common::SUCCESS
    } else {
        line_color_for(palette, scenario)
    };
    common::preview(
        canvas,
        text,
        palette,
        Rect::new(x, y, m::PX_0, m::PX_0),
        "Divider",
        &divider_blocks(palette, scenario, line_color),
        &divider_labels(palette, scenario),
    );
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn divider_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    line_color: u32,
) -> [Block; DIVIDER_BLOCK_COUNT] {
    let rect = line_rect_for(scenario);
    [
        Block::outlined(STAGE_X, STAGE_Y, STAGE_WIDTH, STAGE_HEIGHT, palette.surface),
        Block::new(rect.x, rect.y, rect.width, rect.height, line_color),
        Block::new(
            STAGE_X + m::PX_16,
            STAGE_Y + m::PX_14,
            m::PX_42,
            m::PX_8,
            palette.panel,
        ),
        Block::new(
            STAGE_X + STAGE_WIDTH - m::PX_58,
            STAGE_Y + STAGE_HEIGHT - m::PX_20,
            theme_marker_width(scenario),
            m::PX_6,
            common::TOKEN,
        ),
        Block::new(
            STAGE_X + m::PX_16,
            STAGE_Y + STAGE_HEIGHT - m::PX_18,
            m::PX_38,
            m::PX_4,
            common::WARN,
        ),
    ]
}

pub(super) fn divider_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; DIVIDER_LABEL_COUNT] {
    [
        TextSpec::new(
            LABEL_X,
            m::PX_42,
            m::FONT_9,
            palette.text,
            divider_preset_label(scenario),
        ),
        TextSpec::new(
            LABEL_X,
            m::PX_58,
            m::FONT_8,
            palette.muted,
            "separator line",
        ),
        TextSpec::new(
            LABEL_X,
            m::PX_74,
            m::FONT_8,
            palette.muted,
            "state/action via settings",
        ),
        TextSpec::new(m::PX_48, m::PX_52, m::FONT_8, palette.text, "A"),
    ]
}

pub(super) fn line_rect_for(scenario: ScenarioContext<'_>) -> Rect {
    if scenario.preset_index == VERTICAL_PRESET_INDEX {
        return Rect::new(
            VERTICAL_LINE_X,
            LINE_Y - m::PX_22,
            LINE_HEIGHT,
            VERTICAL_LINE_HEIGHT,
        );
    }
    if scenario.preset_index == INSET_PRESET_INDEX {
        return Rect::new(INSET_X, LINE_Y, INSET_WIDTH, LINE_HEIGHT);
    }
    Rect::new(LINE_X, LINE_Y, LINE_WIDTH, LINE_HEIGHT)
}

#[cfg(test)]
pub(in super::super) fn line_rect_for_test(scenario: ScenarioContext<'_>) -> Rect {
    line_rect_for(scenario)
}

pub(super) fn line_color_for(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == THEME_PRESET_INDEX {
        return palette.accent;
    }
    palette.border
}

pub(super) fn theme_marker_width(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == THEME_PRESET_INDEX {
        return m::PX_42;
    }
    m::PX_14
}

pub(super) fn divider_preset_label(scenario: ScenarioContext<'_>) -> &'static str {
    match scenario.preset_index {
        VERTICAL_PRESET_INDEX => "vertical divider",
        INSET_PRESET_INDEX => "inset divider",
        THEME_PRESET_INDEX => "theme line",
        _ => "horizontal divider",
    }
}

pub(super) fn status_labels(scenario: ScenarioContext<'_>) -> [&'static str; STATUS_LABEL_COUNT] {
    if scenario.screen_state.has_settings_override() {
        return ["action divider", "event size", "state override"];
    }
    ["action ready", "event ready", "state idle"]
}
