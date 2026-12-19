use super::{
    BINARY_CHOICE_AREA_HEIGHT, CONTROL_TEXT_Y, Canvas, ScenarioContext, TextRenderer,
    VisualPalette, checkbox_event_row_rect, checkbox_log_row_rect, checkbox_reset_button_rect,
    checkbox_state_read_button_rect, checkbox_state_row_rect, checkbox_toggle_button_rect,
    choice_chrome, choice_marks, common, m, row_rect,
};

pub(in super::super) fn checkbox(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::frame_with_height(
        canvas,
        text,
        palette,
        x,
        y,
        BINARY_CHOICE_AREA_HEIGHT,
        "Checkbox",
    );
    draw_checkbox_rows(canvas, text, palette, scenario, x, y);
    draw_checkbox_controls(canvas, text, palette, scenario, x, y);
}

pub(super) fn draw_checkbox_rows(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let disabled = scenario.screen_state.is_checkbox_disabled() || scenario.preset_index == m::PX_2;
    for (index, label) in ["Markdown Linter", "Strict mode"].into_iter().enumerate() {
        let focused = scenario.screen_state.is_checkbox_focused_at(index)
            || (scenario.preset_index == m::PX_3
                && index == scenario.screen_state.checkbox_focused_index());
        let checked = scenario.screen_state.is_checkbox_checked_at(index);
        let row = row_rect(index, x, y);
        let hovered_index = scenario.screen_state.checkbox_hovered_index();
        let hovered = hovered_index == Some(index)
            || (hovered_index.is_none()
                && scenario.screen_state.preview_hovered
                && index == m::PX_0);
        let border = choice_chrome::choice_row_border(palette, disabled, hovered, focused);
        choice_chrome::draw_choice_row_with_border(
            canvas, text, palette, row, label, disabled, border,
        );
        choice_marks::draw_checkbox_mark(canvas, palette, x, y, index, checked);
    }
}

pub(super) fn draw_checkbox_controls(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let disabled = scenario.screen_state.is_checkbox_disabled() || scenario.preset_index == m::PX_2;
    let read = checkbox_state_read_button_rect(x, y);
    let toggle = checkbox_toggle_button_rect(x, y);
    let reset = checkbox_reset_button_rect(x, y);
    for (rect, label) in [(read, "state read"), (toggle, "toggle"), (reset, "reset")] {
        choice_chrome::draw_control_background(canvas, palette, rect);
        let text_color = if disabled {
            palette.muted
        } else {
            palette.text
        };
        text.draw(
            canvas,
            label,
            rect.x + m::PX_4,
            rect.y + CONTROL_TEXT_Y,
            m::FONT_13,
            text_color,
        );
    }
    let checked_state = if scenario
        .screen_state
        .is_checkbox_checked_at(scenario.screen_state.checkbox_focused_index())
    {
        "checked=true"
    } else {
        "checked=false"
    };
    draw_status_row(
        canvas,
        text,
        palette,
        checkbox_state_row_rect(x, y),
        checked_state,
    );
    draw_status_row(
        canvas,
        text,
        palette,
        checkbox_event_row_rect(x, y),
        event_label(scenario),
    );
    draw_status_row(
        canvas,
        text,
        palette,
        checkbox_log_row_rect(x, y),
        state_log_label(scenario),
    );
}

pub(super) fn draw_status_row(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    row: super::super::layout_metrics::LayoutRect,
    value: &str,
) {
    choice_chrome::draw_status_background(canvas, palette, row);
    text.draw(
        canvas,
        value,
        row.x + m::PX_4,
        row.y + CONTROL_TEXT_Y,
        m::FONT_13,
        palette.muted,
    );
}

pub(super) fn event_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_event == "none" {
        return "event ready";
    }
    scenario.screen_state.last_event
}

pub(super) fn state_log_label(scenario: ScenarioContext<'_>) -> &'static str {
    scenario.screen_state.state_label
}

pub(super) fn radio_state_log_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.state_label == "idle" {
        return "before=false after=false";
    }
    scenario.screen_state.state_label
}
