use super::{
    Block, CARD_HEIGHT, CARD_WIDTH, CARD_X, CARD_Y, Canvas, DEFAULT_OFFSET, LABEL_X, Rect,
    STACK_BLOCK_COUNT, STACK_LABEL_COUNT, STACK_OVERLAY_PRESET_INDEX, STACK_PAGE,
    STACK_THEME_PRESET_INDEX, STACK_Z_PRESET_INDEX, STAGE_HEIGHT, STAGE_WIDTH, STAGE_X, STAGE_Y,
    STATUS_LABEL_COUNT, ScenarioContext, THEME_OFFSET, TextRenderer, TextSpec, VisualPalette,
    common, draw_status, m,
};

pub(in super::super) fn stack(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let accent = if scenario.screen_state.live.layout.is_page(STACK_PAGE)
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
        "Stack layout",
        &stack_blocks(palette, scenario, accent),
        &stack_labels(palette, scenario),
    );
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn stack_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    accent: u32,
) -> [Block; STACK_BLOCK_COUNT] {
    let offset = if scenario.preset_index == STACK_THEME_PRESET_INDEX {
        THEME_OFFSET
    } else {
        DEFAULT_OFFSET
    };
    [
        Block::outlined(STAGE_X, STAGE_Y, STAGE_WIDTH, STAGE_HEIGHT, palette.surface),
        Block::new(CARD_X, CARD_Y, CARD_WIDTH, CARD_HEIGHT, palette.panel),
        Block::new(
            CARD_X + offset,
            CARD_Y - offset,
            CARD_WIDTH,
            CARD_HEIGHT,
            second_layer_color(scenario, accent),
        ),
        Block::new(
            CARD_X + (offset * 2),
            CARD_Y - (offset * 2),
            CARD_WIDTH,
            CARD_HEIGHT,
            top_layer_color(scenario),
        ),
        Block::new(
            CARD_X + m::PX_118,
            CARD_Y - (offset * 2),
            m::PX_8,
            CARD_HEIGHT,
            common::WARN,
        ),
        Block::new(
            STAGE_X + STAGE_WIDTH - m::PX_36,
            STAGE_Y + m::PX_8,
            overlay_marker_width(scenario),
            m::PX_10,
            common::DANGER,
        ),
    ]
}

pub(super) fn stack_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; STACK_LABEL_COUNT] {
    [
        TextSpec::new(
            LABEL_X,
            m::PX_42,
            m::FONT_9,
            palette.text,
            stack_preset_label(scenario),
        ),
        TextSpec::new(
            LABEL_X,
            m::PX_58,
            m::FONT_8,
            palette.muted,
            "absolute children",
        ),
        TextSpec::new(
            LABEL_X,
            m::PX_74,
            m::FONT_8,
            palette.muted,
            "state/action via settings",
        ),
        TextSpec::new(m::PX_68, m::PX_72, m::FONT_8, palette.background, "z"),
    ]
}

pub(super) fn second_layer_color(scenario: ScenarioContext<'_>, accent: u32) -> u32 {
    if scenario.preset_index == STACK_Z_PRESET_INDEX {
        return common::TOKEN;
    }
    accent
}

pub(super) fn top_layer_color(scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == STACK_OVERLAY_PRESET_INDEX {
        return common::PURPLE;
    }
    common::TOKEN
}

pub(super) fn overlay_marker_width(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == STACK_OVERLAY_PRESET_INDEX {
        return m::PX_28;
    }
    m::PX_12
}

pub(super) fn stack_preset_label(scenario: ScenarioContext<'_>) -> &'static str {
    match scenario.preset_index {
        STACK_Z_PRESET_INDEX => "z order swap",
        STACK_OVERLAY_PRESET_INDEX => "overlay marker",
        STACK_THEME_PRESET_INDEX => "theme offset=18",
        _ => "stack offset=10",
    }
}

pub(super) fn status_labels(scenario: ScenarioContext<'_>) -> [&'static str; STATUS_LABEL_COUNT] {
    if scenario.screen_state.live.layout.is_page(STACK_PAGE) {
        return [
            scenario.screen_state.last_action,
            scenario.screen_state.last_event,
            scenario.screen_state.state_label,
        ];
    }
    if scenario.screen_state.has_settings_override() {
        return ["action stack", "event z-order", "state override"];
    }
    ["action ready", "event ready", "state idle"]
}
