use super::{
    ALIGN_BLOCK_COUNT, ALIGN_LABEL_COUNT, BASELINE_CHILD_Y, BASELINE_PRESET_INDEX, Block,
    CENTER_LINE_X, CENTER_LINE_Y, CHILD_HEIGHT, CHILD_WIDTH, CHILD_Y, Canvas, LABEL_X,
    MIXED_CHILD_WIDTH, MIXED_TEXT_PRESET_INDEX, Rect, STAGE_HEIGHT, STAGE_WIDTH, STAGE_X, STAGE_Y,
    ScenarioContext, THEME_ALIGN_PRESET_INDEX, TextRenderer, TextSpec, VisualPalette, common,
    draw_status, m,
};

pub(in super::super) fn align_center(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let accent = if scenario.screen_state.state_label == "keyboard=center" {
        common::TOKEN
    } else if scenario.screen_state.has_settings_override()
        || scenario.screen_state.live.layout.is_page("align-center")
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
        "AlignCenter layout",
        &align_blocks(palette, scenario, accent),
        &align_labels(palette, scenario),
    );
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn align_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    accent: u32,
) -> [Block; ALIGN_BLOCK_COUNT] {
    let child_width = child_width_for(scenario);
    let child_x = STAGE_X + (STAGE_WIDTH - child_width) / 2;
    [
        Block::outlined(STAGE_X, STAGE_Y, STAGE_WIDTH, STAGE_HEIGHT, palette.surface),
        Block::new(
            CENTER_LINE_X,
            STAGE_Y + m::PX_6,
            m::PX_2,
            STAGE_HEIGHT - m::PX_12,
            common::WARN,
        ),
        Block::new(
            STAGE_X + m::PX_12,
            CENTER_LINE_Y,
            STAGE_WIDTH - m::PX_24,
            m::PX_2,
            common::WARN,
        ),
        Block::new(
            child_x,
            child_y_for(scenario),
            child_width,
            CHILD_HEIGHT,
            accent,
        ),
        Block::new(
            child_x + m::PX_12,
            child_y_for(scenario) + m::PX_8,
            child_width - m::PX_24,
            m::PX_4,
            common::TOKEN,
        ),
        Block::new(
            child_x + child_width - m::PX_14,
            child_y_for(scenario) + m::PX_4,
            theme_marker_width(scenario),
            CHILD_HEIGHT - m::PX_8,
            common::PURPLE,
        ),
    ]
}

pub(super) fn align_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; ALIGN_LABEL_COUNT] {
    [
        TextSpec::new(
            LABEL_X,
            m::PX_42,
            m::FONT_9,
            palette.text,
            align_preset_label(scenario),
        ),
        TextSpec::new(
            LABEL_X,
            m::PX_58,
            m::FONT_8,
            palette.muted,
            "centered child",
        ),
        TextSpec::new(
            LABEL_X,
            m::PX_74,
            m::FONT_8,
            palette.muted,
            "state/action via settings",
        ),
        TextSpec::new(m::PX_108, m::PX_68, m::FONT_8, palette.background, "center"),
    ]
}

pub(super) fn child_width_for(scenario: ScenarioContext<'_>) -> usize {
    if scenario.screen_state.live.layout.is_page("align-center")
        && scenario.screen_state.live.layout.resized()
    {
        return MIXED_CHILD_WIDTH;
    }
    if scenario.preset_index == MIXED_TEXT_PRESET_INDEX {
        return MIXED_CHILD_WIDTH;
    }
    CHILD_WIDTH
}

pub(super) fn child_y_for(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == BASELINE_PRESET_INDEX {
        return BASELINE_CHILD_Y;
    }
    CHILD_Y
}

pub(super) fn theme_marker_width(scenario: ScenarioContext<'_>) -> usize {
    if scenario.screen_state.state_label == "keyboard=center" {
        return m::PX_26;
    }
    if scenario.screen_state.live.layout.is_page("align-center")
        && (scenario.screen_state.live.layout.hovered()
            || scenario.screen_state.live.layout.focused())
    {
        return m::PX_18;
    }
    if scenario.preset_index == THEME_ALIGN_PRESET_INDEX {
        return m::PX_22;
    }
    m::PX_8
}

pub(super) fn align_preset_label(scenario: ScenarioContext<'_>) -> &'static str {
    match scenario.preset_index {
        BASELINE_PRESET_INDEX => "baseline center",
        MIXED_TEXT_PRESET_INDEX => "mixed text width",
        THEME_ALIGN_PRESET_INDEX => "theme marker",
        _ => "center box",
    }
}
