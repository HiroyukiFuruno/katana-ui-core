use super::{
    CONTROL_BUTTON_GAP, Canvas, ScenarioContext, TextRenderer, VIRTUAL_PRESET_INDEX, VisualPalette,
    m, selection_list_keyboard_next_button_rect, selection_list_multi_toggle_button_rect,
    selection_list_reset_button_rect, selection_list_select_row_button_rect,
    selection_list_state_read_button_rect, sm,
};

pub(super) fn draw_status(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let rows = [
        status_action(scenario),
        status_event(scenario),
        status_state(scenario),
    ];
    for (index, row) in rows.into_iter().enumerate() {
        let row_y = y + sm::STATUS_Y + index * (sm::STATUS_HEIGHT + sm::STATUS_GAP);
        canvas.fill_rect(
            x + sm::STATUS_X,
            row_y,
            sm::STATUS_WIDTH,
            sm::STATUS_HEIGHT,
            palette.panel,
        );
        canvas.stroke_rect(
            x + sm::STATUS_X,
            row_y,
            sm::STATUS_WIDTH,
            sm::STATUS_HEIGHT,
            palette.border,
        );
        text.draw(
            canvas,
            row,
            x + sm::STATUS_X + sm::TEXT_X,
            row_y + sm::TEXT_Y,
            m::FONT_8,
            palette.muted,
        );
    }
}

pub(super) fn status_action(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_action == "none" {
        return "action ready";
    }
    scenario.screen_state.last_action
}

pub(super) fn status_event(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_event == "none" {
        return "event ready";
    }
    scenario.screen_state.last_event
}

pub(super) fn status_state(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == VIRTUAL_PRESET_INDEX {
        return "virtual rows=1000";
    }
    if scenario.screen_state.state_label == "idle" {
        return "single=none multi=none focus=none";
    }
    scenario.screen_state.state_label
}

pub(super) fn draw_controls(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    x: usize,
    y: usize,
) {
    for (rect, label) in [
        (selection_list_state_read_button_rect(x, y), "state"),
        (selection_list_select_row_button_rect(x, y), "select"),
        (selection_list_multi_toggle_button_rect(x, y), "multi"),
        (selection_list_keyboard_next_button_rect(x, y), "next"),
        (selection_list_reset_button_rect(x, y), "reset"),
    ] {
        canvas.fill_rect(rect.x, rect.y, rect.width, rect.height, palette.surface);
        canvas.stroke_rect(rect.x, rect.y, rect.width, rect.height, palette.border);
        text.draw(
            canvas,
            label,
            rect.x + CONTROL_BUTTON_GAP,
            rect.y + sm::TEXT_Y,
            m::FONT_8,
            palette.text,
        );
    }
}
