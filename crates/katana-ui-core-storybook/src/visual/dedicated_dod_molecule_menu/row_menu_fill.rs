use super::{
    Block, Canvas, DISABLED_PRESET_INDEX, FIRST_ROW_Y, MENU_BLOCK_COUNT, PANEL_HEIGHT, PANEL_WIDTH,
    PANEL_X, PANEL_Y, ROW_GAP, ROW_HEIGHT, ROW_TEXT_X_OFFSET, ROW_TEXT_Y_OFFSET, ROW_WIDTH, ROW_X,
    Rect, SHORTCUT_PRESET_INDEX, STATUS_X, STATUS_Y, ScenarioContext, THEME_PRESET_INDEX,
    TextRenderer, TextSpec, VisualPalette, common, m,
};

pub(in super::super) fn menu(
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
        "Menu panel",
        &menu_blocks(palette, scenario),
        &[
            TextSpec::new(
                ROW_X + ROW_TEXT_X_OFFSET,
                FIRST_ROW_Y + ROW_TEXT_Y_OFFSET,
                m::FONT_8,
                palette.text,
                first_row_label(scenario),
            ),
            TextSpec::new(
                ROW_X + ROW_TEXT_X_OFFSET,
                FIRST_ROW_Y + ROW_HEIGHT + ROW_GAP + ROW_TEXT_Y_OFFSET,
                m::FONT_8,
                second_row_text_color(palette, scenario),
                second_row_label(scenario),
            ),
            TextSpec::new(
                STATUS_X,
                STATUS_Y,
                m::FONT_8,
                palette.muted,
                menu_status_label(scenario),
            ),
        ],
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
    let highlighted =
        scenario.screen_state.preview_hovered || scenario.screen_state.is_button_focused();
    if !highlighted {
        return;
    }
    canvas.stroke_rect(
        x + ROW_X,
        y + FIRST_ROW_Y,
        ROW_WIDTH,
        ROW_HEIGHT,
        palette.hover_border,
    );
}

pub(super) fn menu_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; MENU_BLOCK_COUNT] {
    [
        Block::outlined(
            PANEL_X,
            PANEL_Y,
            PANEL_WIDTH,
            PANEL_HEIGHT,
            panel_fill(palette, scenario),
        ),
        Block::outlined(
            ROW_X,
            FIRST_ROW_Y,
            ROW_WIDTH,
            ROW_HEIGHT,
            first_row_fill(palette, scenario),
        ),
        Block::outlined(
            ROW_X,
            FIRST_ROW_Y + ROW_HEIGHT + ROW_GAP,
            ROW_WIDTH,
            ROW_HEIGHT,
            second_row_fill(palette, scenario),
        ),
    ]
}

pub(super) fn panel_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == THEME_PRESET_INDEX {
        return palette.background;
    }
    palette.panel
}

pub(super) fn first_row_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.selection.select_selected_index == Some(0)
        || scenario.screen_state.has_widget_action()
        || scenario.screen_state.has_settings_override()
        || scenario.preset_index == SHORTCUT_PRESET_INDEX
    {
        return palette.accent;
    }
    palette.surface
}

pub(super) fn second_row_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == DISABLED_PRESET_INDEX {
        return palette.panel;
    }
    if scenario.screen_state.selection.select_selected_index == Some(1) {
        return palette.accent;
    }
    if scenario.preset_index == THEME_PRESET_INDEX {
        return common::TOKEN;
    }
    palette.surface
}

pub(super) fn second_row_text_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == DISABLED_PRESET_INDEX {
        return palette.muted;
    }
    palette.text
}

pub(super) fn first_row_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == SHORTCUT_PRESET_INDEX {
        return "Open Cmd+O";
    }
    "Open"
}

pub(super) fn second_row_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == DISABLED_PRESET_INDEX {
        return "Disabled";
    }
    "Close"
}

pub(super) fn menu_status_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.selection.select_open {
        return "callback: menu_opened";
    }
    if scenario.screen_state.selection.select_selected_index == Some(0) {
        return "callback: open";
    }
    if scenario.screen_state.selection.select_selected_index == Some(1) {
        return "callback: close";
    }
    "state: closed"
}
