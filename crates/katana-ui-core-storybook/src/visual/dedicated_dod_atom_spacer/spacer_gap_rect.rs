use super::{
    Block, Canvas, DENSE_GAP, DENSE_PRESET_INDEX, FIXED_GAP, FLEX_GAP, FLEX_PRESET_INDEX,
    ITEM_HEIGHT, ITEM_WIDTH, ITEM_X, ITEM_Y, LABEL_X, Rect, SPACER_BLOCK_COUNT, SPACER_LABEL_COUNT,
    STAGE_HEIGHT, STAGE_WIDTH, STAGE_X, STAGE_Y, STATUS_LABEL_COUNT, ScenarioContext,
    THEME_PRESET_INDEX, TextRenderer, TextSpec, VisualPalette, common, draw_status, m,
};

pub(in super::super) fn spacer(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let gap_color = if scenario.screen_state.has_settings_override() {
        common::SUCCESS
    } else {
        gap_color_for(palette, scenario)
    };
    common::preview(
        canvas,
        text,
        palette,
        Rect::new(x, y, m::PX_0, m::PX_0),
        "Spacer",
        &spacer_blocks(palette, scenario, gap_color),
        &spacer_labels(palette, scenario),
    );
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn spacer_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    gap_color: u32,
) -> [Block; SPACER_BLOCK_COUNT] {
    let gap_rect = gap_rect_for(scenario);
    let right_x = gap_rect.x + gap_rect.width;
    [
        Block::outlined(STAGE_X, STAGE_Y, STAGE_WIDTH, STAGE_HEIGHT, palette.surface),
        Block::new(ITEM_X, ITEM_Y, ITEM_WIDTH, ITEM_HEIGHT, palette.panel),
        Block::outlined(
            gap_rect.x,
            gap_rect.y,
            gap_rect.width,
            gap_rect.height,
            gap_color,
        ),
        Block::new(right_x, ITEM_Y, ITEM_WIDTH, ITEM_HEIGHT, palette.panel),
        Block::new(
            gap_rect.x,
            ITEM_Y + m::PX_10,
            gap_rect.width,
            m::PX_4,
            gap_color,
        ),
        Block::new(
            STAGE_X + STAGE_WIDTH - m::PX_58,
            STAGE_Y + STAGE_HEIGHT - m::PX_20,
            theme_marker_width(scenario),
            m::PX_6,
            common::TOKEN,
        ),
    ]
}

pub(super) fn gap_rect_for(scenario: ScenarioContext<'_>) -> Rect {
    Rect::new(
        ITEM_X + ITEM_WIDTH,
        ITEM_Y,
        gap_width_for(scenario),
        ITEM_HEIGHT,
    )
}

#[cfg(test)]
pub(in super::super) fn gap_rect_for_test(scenario: ScenarioContext<'_>) -> Rect {
    gap_rect_for(scenario)
}

pub(super) fn spacer_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; SPACER_LABEL_COUNT] {
    [
        TextSpec::new(
            LABEL_X,
            m::PX_42,
            m::FONT_9,
            palette.text,
            spacer_preset_label(scenario),
        ),
        TextSpec::new(LABEL_X, m::PX_58, m::FONT_8, palette.muted, "layout gap"),
        TextSpec::new(
            LABEL_X,
            m::PX_74,
            m::FONT_8,
            palette.muted,
            "state/action via settings",
        ),
        TextSpec::new(m::PX_52, m::PX_64, m::FONT_8, palette.text, "A"),
    ]
}

pub(super) fn gap_width_for(scenario: ScenarioContext<'_>) -> usize {
    match scenario.preset_index {
        FLEX_PRESET_INDEX => FLEX_GAP,
        DENSE_PRESET_INDEX => DENSE_GAP,
        _ => FIXED_GAP,
    }
}

pub(super) fn gap_color_for(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == THEME_PRESET_INDEX {
        return palette.accent;
    }
    common::WARN
}

pub(super) fn theme_marker_width(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == THEME_PRESET_INDEX {
        return m::PX_42;
    }
    m::PX_14
}

pub(super) fn spacer_preset_label(scenario: ScenarioContext<'_>) -> &'static str {
    match scenario.preset_index {
        FLEX_PRESET_INDEX => "flex gap",
        DENSE_PRESET_INDEX => "dense gap",
        THEME_PRESET_INDEX => "theme gap",
        _ => "fixed gap",
    }
}

pub(super) fn status_labels(scenario: ScenarioContext<'_>) -> [&'static str; STATUS_LABEL_COUNT] {
    if scenario.screen_state.has_settings_override() {
        return ["action spacer", "event gap", "state override"];
    }
    ["action ready", "event ready", "state idle"]
}
