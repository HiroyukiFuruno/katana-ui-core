use super::{
    BINARY_CHOICE_AREA_HEIGHT, CONTROL_TEXT_Y, Canvas, ScenarioContext, TextRenderer,
    VisualPalette, choice_chrome, choice_marks, common, draw_status_row, event_label, m,
    radio_event_row_rect, radio_log_row_rect, radio_reset_button_rect, radio_select_button_rect,
    radio_state_log_label, radio_state_read_button_rect, radio_state_row_rect, row_rect,
};

pub(in super::super) fn radio(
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
        "Radio",
    );
    draw_radio_rows(canvas, text, palette, scenario, x, y);
    draw_radio_controls(canvas, text, palette, scenario, x, y);
}

pub(super) fn draw_radio_rows(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let selected = radio_selected_index(scenario);
    let focused = scenario.screen_state.is_radio_focused() || scenario.preset_index == m::PX_3;
    let focused_index = if scenario.screen_state.is_radio_focused() {
        m::PX_0
    } else {
        m::PX_1
    };
    let disabled = scenario.screen_state.is_radio_disabled();
    for (index, label) in ["Preview", "Code"].into_iter().enumerate() {
        let row = row_rect(index, x, y);
        let hovered = scenario.screen_state.preview_hovered && index == m::PX_0;
        let active = selected == Some(index) || (focused && index == focused_index);
        let border = choice_chrome::choice_row_border(palette, disabled, hovered, active);
        choice_chrome::draw_choice_row_with_border(
            canvas, text, palette, row, label, disabled, border,
        );
        choice_marks::draw_radio_mark(canvas, palette, x, y, index, selected == Some(index));
    }
}

pub(super) fn radio_selected_index(scenario: ScenarioContext<'_>) -> Option<usize> {
    if scenario.screen_state.has_radio_selection() {
        return Some(scenario.screen_state.radio_selected_index());
    }
    if scenario.screen_state.is_radio_selected() {
        return Some(m::PX_0);
    }
    if scenario.preset_index == m::PX_0 {
        return None;
    }
    if scenario.preset_index == m::PX_2 {
        return Some(m::PX_1);
    }
    Some(m::PX_0)
}

pub(super) fn draw_radio_controls(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let read = radio_state_read_button_rect(x, y);
    let select = radio_select_button_rect(x, y);
    let reset = radio_reset_button_rect(x, y);
    for (rect, label) in [(read, "state read"), (select, "select"), (reset, "reset")] {
        choice_chrome::draw_control_background(canvas, palette, rect);
        text.draw(
            canvas,
            label,
            rect.x + m::PX_4,
            rect.y + CONTROL_TEXT_Y,
            m::FONT_13,
            palette.text,
        );
    }
    let selected_state = if scenario.screen_state.is_radio_selected() {
        "selected=true"
    } else {
        "selected=false"
    };
    draw_status_row(
        canvas,
        text,
        palette,
        radio_state_row_rect(x, y),
        selected_state,
    );
    draw_status_row(
        canvas,
        text,
        palette,
        radio_event_row_rect(x, y),
        event_label(scenario),
    );
    draw_status_row(
        canvas,
        text,
        palette,
        radio_log_row_rect(x, y),
        radio_state_log_label(scenario),
    );
}
