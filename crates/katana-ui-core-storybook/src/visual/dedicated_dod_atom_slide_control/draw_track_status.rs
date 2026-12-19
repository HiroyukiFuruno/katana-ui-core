use super::{
    BASE_STEP_MARK_COUNT, Canvas, DENSE_STEP_MARK_COUNT, KNOB_SIZE, KNOB_Y_OFFSET, MAX_VALUE,
    STATUS_GAP, STATUS_HEIGHT, STATUS_ROW_COUNT, STATUS_WIDTH, STATUS_X, STATUS_Y, STEP_HEIGHT,
    STEP_PRESET_INDEX, STEP_WIDTH, STEP_Y, ScenarioContext, TEXT_X, TEXT_Y, THEME_PRESET_INDEX,
    TRACK_HEIGHT, TRACK_WIDTH, TRACK_X, TRACK_Y, TextRenderer, VisualPalette, action_label, common,
    event_label, knob_color, m, state_label, value_for,
};

pub(in super::super) fn slide_control(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::frame(canvas, text, palette, x, y, "SlideControl");
    draw_track(canvas, palette, scenario, x, y);
    draw_steps(canvas, palette, scenario, x, y);
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn draw_track(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let value = value_for(scenario);
    let filled_width = TRACK_WIDTH * value / MAX_VALUE;
    let track_fill = track_color(palette, scenario);
    canvas.fill_rect(
        x + TRACK_X,
        y + TRACK_Y,
        TRACK_WIDTH,
        TRACK_HEIGHT,
        track_fill,
    );
    canvas.fill_rect(
        x + TRACK_X,
        y + TRACK_Y,
        filled_width,
        TRACK_HEIGHT,
        palette.accent,
    );
    let knob_x = x + TRACK_X + filled_width.saturating_sub(KNOB_SIZE / 2);
    canvas.fill_rect(
        knob_x,
        y + TRACK_Y - KNOB_Y_OFFSET,
        KNOB_SIZE,
        KNOB_SIZE,
        knob_color(palette, scenario),
    );
    canvas.stroke_rect(
        knob_x,
        y + TRACK_Y - KNOB_Y_OFFSET,
        KNOB_SIZE,
        KNOB_SIZE,
        palette.border,
    );
    draw_track_interaction_chrome(canvas, palette, scenario, x, y, knob_x);
}

pub(super) fn draw_track_interaction_chrome(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
    knob_x: usize,
) {
    if scenario.screen_state.preview_hovered {
        canvas.stroke_rect(
            x + TRACK_X,
            y + TRACK_Y.saturating_sub(m::PX_2),
            TRACK_WIDTH,
            TRACK_HEIGHT + m::PX_4,
            common::WARN,
        );
    }
    if scenario.screen_state.is_button_focused() {
        canvas.stroke_rect(
            knob_x.saturating_sub(m::PX_2),
            y + TRACK_Y - KNOB_Y_OFFSET - m::PX_2,
            KNOB_SIZE + m::PX_4,
            KNOB_SIZE + m::PX_4,
            palette.accent,
        );
    }
}

pub(super) fn draw_steps(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let marks = if scenario.preset_index == STEP_PRESET_INDEX {
        DENSE_STEP_MARK_COUNT
    } else {
        BASE_STEP_MARK_COUNT
    };
    for index in 0..marks {
        let mark_x = x + TRACK_X + index * (TRACK_WIDTH / (marks - 1));
        canvas.fill_rect(mark_x, y + STEP_Y, STEP_WIDTH, STEP_HEIGHT, palette.border);
    }
}

pub(super) fn draw_status(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    for (index, row) in status_rows(scenario).into_iter().enumerate() {
        let row_x = x + STATUS_X + index * (STATUS_WIDTH + STATUS_GAP);
        canvas.fill_rect(
            row_x,
            y + STATUS_Y,
            STATUS_WIDTH,
            STATUS_HEIGHT,
            palette.panel,
        );
        canvas.stroke_rect(
            row_x,
            y + STATUS_Y,
            STATUS_WIDTH,
            STATUS_HEIGHT,
            palette.border,
        );
        text.draw(
            canvas,
            row,
            row_x + TEXT_X,
            y + STATUS_Y + TEXT_Y,
            m::FONT_8,
            palette.muted,
        );
    }
}

pub(super) fn track_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == THEME_PRESET_INDEX {
        return palette.panel;
    }
    palette.surface
}

pub(super) fn status_rows(scenario: ScenarioContext<'_>) -> [&'static str; STATUS_ROW_COUNT] {
    [
        action_label(scenario),
        event_label(scenario),
        state_label(scenario),
    ]
}
