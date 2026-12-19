use super::{
    Canvas, ITEMS_PRESET_INDEX, MULTI_FOCUS_INDEX, MULTI_MARK_SIZE, MULTI_MARK_X_OFFSET,
    MULTI_MARK_Y_OFFSET, MULTI_PRESET_INDEX, MULTI_PRESET_MASK, ROW_LABELS, SELECT_PRESET_INDEX,
    SELECTED_ROW_INDEX, ScenarioContext, THEME_PRESET_INDEX, TextRenderer, VIRTUAL_PRESET_INDEX,
    VisualPalette, common, draw_controls, draw_status, m, sm,
};

pub(in super::super) fn selection_list(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::frame(canvas, text, palette, x, y, "SelectionList");
    draw_rows(canvas, text, palette, scenario, x, y);
    draw_controls(canvas, text, palette, x, y);
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn draw_rows(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let fill = list_surface(palette, scenario);
    canvas.fill_rect(
        x + sm::TRIGGER_X,
        y + sm::SELECTION_LIST_Y,
        sm::TRIGGER_WIDTH,
        sm::SELECTION_LIST_ROW_HEIGHT * ROW_LABELS.len(),
        fill,
    );

    for (index, label) in ROW_LABELS.iter().enumerate() {
        let row_y = y + sm::SELECTION_LIST_Y + index * sm::SELECTION_LIST_ROW_HEIGHT;
        draw_row_state(canvas, palette, scenario, x, row_y, index);
        text.draw(
            canvas,
            label,
            x + sm::TRIGGER_X + sm::TEXT_X,
            row_y + m::PX_3,
            m::FONT_7,
            palette.text,
        );
        canvas.stroke_rect(
            x + sm::TRIGGER_X,
            row_y + sm::SELECTION_LIST_ROW_HEIGHT - 1,
            sm::TRIGGER_WIDTH,
            1,
            palette.border,
        );
    }
    if scenario.preset_index == THEME_PRESET_INDEX {
        canvas.stroke_rect(
            x + sm::TRIGGER_X,
            y + sm::SELECTION_LIST_Y,
            sm::TRIGGER_WIDTH,
            sm::SELECTION_LIST_ROW_HEIGHT * ROW_LABELS.len(),
            palette.accent,
        );
    }
}

pub(super) fn draw_row_state(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    row_y: usize,
    index: usize,
) {
    if selection_list_selected_index(scenario) == Some(index) {
        canvas.fill_rect(
            x + sm::TRIGGER_X + sm::OPTION_ROW_INSET,
            row_y,
            sm::TRIGGER_WIDTH - sm::OPTION_ROW_WIDTH_REDUCTION,
            sm::SELECTION_LIST_ROW_HEIGHT,
            palette.accent,
        );
    }
    if selection_list_multi_mask(scenario) & (1u8 << index) != 0 {
        canvas.fill_rect(
            x + sm::TRIGGER_X + MULTI_MARK_X_OFFSET,
            row_y + MULTI_MARK_Y_OFFSET,
            MULTI_MARK_SIZE,
            MULTI_MARK_SIZE,
            palette.accent,
        );
    }
    if selection_list_focus_index(scenario) == Some(index) {
        canvas.stroke_rect(
            x + sm::TRIGGER_X + sm::OPTION_ROW_INSET,
            row_y,
            sm::TRIGGER_WIDTH - sm::OPTION_ROW_WIDTH_REDUCTION,
            sm::SELECTION_LIST_ROW_HEIGHT,
            palette.text,
        );
    }
}

pub(super) fn list_surface(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == VIRTUAL_PRESET_INDEX {
        return common::TOKEN;
    }
    if scenario.preset_index == THEME_PRESET_INDEX {
        return palette.background;
    }
    palette.surface
}

pub(super) fn selection_list_selected_index(scenario: ScenarioContext<'_>) -> Option<usize> {
    if scenario
        .screen_state
        .selection
        .selection_list_selected_index
        .is_some()
    {
        return scenario
            .screen_state
            .selection
            .selection_list_selected_index;
    }
    if scenario.preset_index == SELECT_PRESET_INDEX {
        return Some(SELECTED_ROW_INDEX);
    }
    None
}

pub(super) fn selection_list_multi_mask(scenario: ScenarioContext<'_>) -> u8 {
    if scenario.screen_state.selection.selection_list_multi_mask != 0 {
        return scenario.screen_state.selection.selection_list_multi_mask;
    }
    if scenario.preset_index == MULTI_PRESET_INDEX {
        return MULTI_PRESET_MASK;
    }
    0
}

pub(super) fn selection_list_focus_index(scenario: ScenarioContext<'_>) -> Option<usize> {
    if scenario
        .screen_state
        .selection
        .selection_list_focus_index
        .is_some()
    {
        return scenario.screen_state.selection.selection_list_focus_index;
    }
    match scenario.preset_index {
        SELECT_PRESET_INDEX => Some(SELECTED_ROW_INDEX),
        MULTI_PRESET_INDEX => Some(MULTI_FOCUS_INDEX),
        ITEMS_PRESET_INDEX | THEME_PRESET_INDEX | VIRTUAL_PRESET_INDEX => None,
        _ => None,
    }
}
