use super::{
    ANCHOR_HEIGHT, ANCHOR_PRESET_INDEX, ANCHOR_WIDTH, ANCHOR_X, ANCHOR_Y, BLOCK_COUNT,
    BUBBLE_EDGE_X, BUBBLE_HEIGHT, BUBBLE_WIDTH, BUBBLE_X, BUBBLE_Y, Block, Canvas, EDGE_ANCHOR_X,
    EDGE_PRESET_INDEX, HOVER_PRESET_INDEX, LABEL_COUNT, LABEL_X_OFFSET, LABEL_Y_OFFSET,
    POINTER_Y_OFFSET, Rect, STATUS_GAP, STATUS_HEIGHT, STATUS_TEXT_X, STATUS_TEXT_Y, STATUS_WIDTH,
    STATUS_X, STATUS_Y, ScenarioContext, THEME_PRESET_INDEX, TextRenderer, TextSpec, VisualPalette,
    action_label, anchor_fill, anchor_text, bubble_label, bubble_text, common, event_label, m,
    pointer_fill, pointer_height, pointer_width, state_label,
};

pub(in super::super) fn tooltip(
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
        "Tooltip",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    let bubble_x = bubble_x(scenario);
    let anchor_x = anchor_x(scenario);
    [
        Block::outlined(
            bubble_x,
            BUBBLE_Y,
            bubble_width(scenario),
            bubble_height(scenario),
            bubble_fill(palette, scenario),
        ),
        Block::new(
            anchor_x + ANCHOR_WIDTH / 2,
            ANCHOR_Y - POINTER_Y_OFFSET,
            pointer_width(scenario),
            pointer_height(scenario),
            pointer_fill(palette, scenario),
        ),
        Block::outlined(
            anchor_x,
            ANCHOR_Y,
            ANCHOR_WIDTH,
            ANCHOR_HEIGHT,
            anchor_fill(palette, scenario),
        ),
        Block::outlined(
            STATUS_X,
            STATUS_Y,
            STATUS_WIDTH,
            STATUS_HEIGHT,
            palette.panel,
        ),
        Block::outlined(
            STATUS_X + STATUS_WIDTH + STATUS_GAP,
            STATUS_Y,
            STATUS_WIDTH,
            STATUS_HEIGHT,
            palette.panel,
        ),
    ]
}

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    let bubble_x = bubble_x(scenario);
    let anchor_x = anchor_x(scenario);
    [
        TextSpec::new(
            bubble_x + LABEL_X_OFFSET,
            BUBBLE_Y + LABEL_Y_OFFSET,
            m::FONT_8,
            bubble_text(palette, scenario),
            bubble_label(scenario),
        ),
        TextSpec::new(
            anchor_x + LABEL_X_OFFSET,
            ANCHOR_Y + LABEL_Y_OFFSET,
            m::FONT_8,
            anchor_text(palette, scenario),
            "anchor",
        ),
        TextSpec::new(
            STATUS_X + STATUS_TEXT_X,
            STATUS_Y + STATUS_TEXT_Y,
            m::FONT_7,
            palette.muted,
            action_label(scenario),
        ),
        TextSpec::new(
            STATUS_X + STATUS_WIDTH + STATUS_GAP + STATUS_TEXT_X,
            STATUS_Y + STATUS_TEXT_Y,
            m::FONT_7,
            palette.muted,
            event_label(scenario),
        ),
        TextSpec::new(
            STATUS_X + (STATUS_WIDTH + STATUS_GAP) * 2 + STATUS_TEXT_X,
            STATUS_Y + STATUS_TEXT_Y,
            m::FONT_7,
            palette.muted,
            state_label(scenario),
        ),
    ]
}

pub(super) fn bubble_x(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == EDGE_PRESET_INDEX {
        return BUBBLE_EDGE_X;
    }
    BUBBLE_X
}

pub(super) fn anchor_x(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == EDGE_PRESET_INDEX {
        return EDGE_ANCHOR_X;
    }
    ANCHOR_X
}

pub(super) fn bubble_width(scenario: ScenarioContext<'_>) -> usize {
    if bubble_visible(scenario) {
        return BUBBLE_WIDTH;
    }
    m::PX_0
}

pub(super) fn bubble_height(scenario: ScenarioContext<'_>) -> usize {
    if bubble_visible(scenario) {
        return BUBBLE_HEIGHT;
    }
    m::PX_0
}

pub(super) fn bubble_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if !bubble_visible(scenario) {
        return palette.panel;
    }
    if scenario.screen_state.has_settings_override() {
        return common::WARN;
    }
    if scenario.preset_index == THEME_PRESET_INDEX {
        return common::TOKEN;
    }
    if is_open(scenario) {
        return palette.accent;
    }
    palette.surface
}

pub(super) fn is_open(scenario: ScenarioContext<'_>) -> bool {
    scenario.preset_index == HOVER_PRESET_INDEX || scenario.screen_state.is_tooltip_open()
}

pub(super) fn bubble_visible(scenario: ScenarioContext<'_>) -> bool {
    scenario.preset_index != ANCHOR_PRESET_INDEX
        || scenario.screen_state.is_tooltip_open()
        || scenario.screen_state.has_settings_override()
}
