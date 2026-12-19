use super::{
    BLOCK_COUNT, Block, Canvas, DISABLED_PRESET_INDEX, FIRST_ITEM_Y, ITEM_HEIGHT,
    ITEM_LABEL_X_OFFSET, ITEM_LABEL_Y_OFFSET, ITEM_WIDTH, ITEM_X, LABEL_COUNT, LABEL_X_OFFSET,
    LABEL_Y_OFFSET, MENU_HEIGHT, MENU_WIDTH, MENU_X, MENU_Y, Rect, SECOND_ITEM_Y, STRIPE_WIDTH,
    ScenarioContext, THEME_PRESET_INDEX, TRIGGER_HEIGHT, TRIGGER_WIDTH, TRIGGER_X, TRIGGER_Y,
    TextRenderer, TextSpec, VisualPalette, common, first_item_label, first_item_text, is_open, m,
    second_item_fill, second_item_label, second_item_text, trigger_label,
};

pub(in super::super) fn menu_button(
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
        "Menu button panel",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
    draw_interaction_border(canvas, palette, scenario, x, y);
}

pub(super) fn draw_interaction_border(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    if scenario.preset_index == DISABLED_PRESET_INDEX {
        return;
    }
    let highlighted =
        scenario.screen_state.preview_hovered || scenario.screen_state.is_button_focused();
    if !highlighted {
        return;
    }
    canvas.stroke_rect(
        x + TRIGGER_X,
        y + TRIGGER_Y,
        TRIGGER_WIDTH,
        TRIGGER_HEIGHT,
        palette.hover_border,
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    [
        Block::outlined(
            TRIGGER_X,
            TRIGGER_Y,
            TRIGGER_WIDTH,
            TRIGGER_HEIGHT,
            trigger_fill(palette, scenario),
        ),
        Block::new(
            TRIGGER_X,
            TRIGGER_Y,
            STRIPE_WIDTH,
            TRIGGER_HEIGHT,
            trigger_marker(palette, scenario),
        ),
        Block::outlined(
            MENU_X,
            MENU_Y,
            MENU_WIDTH,
            MENU_HEIGHT,
            menu_fill(palette, scenario),
        ),
        Block::outlined(
            ITEM_X,
            FIRST_ITEM_Y,
            ITEM_WIDTH,
            ITEM_HEIGHT,
            first_item_fill(palette, scenario),
        ),
        Block::outlined(
            ITEM_X,
            SECOND_ITEM_Y,
            ITEM_WIDTH,
            ITEM_HEIGHT,
            second_item_fill(palette, scenario),
        ),
    ]
}

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    [
        TextSpec::new(
            TRIGGER_X + LABEL_X_OFFSET,
            TRIGGER_Y + LABEL_Y_OFFSET,
            m::FONT_8,
            trigger_text(palette, scenario),
            trigger_label(scenario),
        ),
        TextSpec::new(
            ITEM_X + ITEM_LABEL_X_OFFSET,
            FIRST_ITEM_Y + ITEM_LABEL_Y_OFFSET,
            m::FONT_8,
            first_item_text(palette, scenario),
            first_item_label(scenario),
        ),
        TextSpec::new(
            ITEM_X + ITEM_LABEL_X_OFFSET,
            SECOND_ITEM_Y + ITEM_LABEL_Y_OFFSET,
            m::FONT_8,
            second_item_text(palette, scenario),
            second_item_label(scenario),
        ),
    ]
}

pub(super) fn trigger_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == THEME_PRESET_INDEX {
        return common::TOKEN;
    }
    if scenario.screen_state.has_settings_override() {
        return palette.accent;
    }
    if scenario.preset_index == DISABLED_PRESET_INDEX {
        return palette.panel;
    }
    palette.surface
}

pub(super) fn trigger_marker(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if is_open(scenario) {
        return common::SUCCESS;
    }
    if scenario.preset_index == DISABLED_PRESET_INDEX {
        return palette.muted;
    }
    palette.accent
}

pub(super) fn menu_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if is_open(scenario) || scenario.preset_index == THEME_PRESET_INDEX {
        return palette.panel;
    }
    palette.background
}

pub(super) fn first_item_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == THEME_PRESET_INDEX {
        return palette.background;
    }
    if is_open(scenario) {
        return palette.accent;
    }
    menu_fill(palette, scenario)
}

pub(super) fn trigger_text(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == DISABLED_PRESET_INDEX {
        return palette.muted;
    }
    palette.text
}
