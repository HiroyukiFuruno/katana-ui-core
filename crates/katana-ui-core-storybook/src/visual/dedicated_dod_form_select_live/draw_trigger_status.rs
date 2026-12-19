use super::{
    Canvas, DISABLED_PRESET_INDEX, PLACEHOLDER_PRESET_INDEX, ScenarioContext, TextRenderer,
    TextVerticalBox, VisualPalette, common, draw_controls, m, select_open, select_value,
    selected_index, sm, status_event, status_state,
};

pub(in super::super) fn select_box(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::frame(canvas, text, palette, x, y, "SelectBox");
    draw_trigger(canvas, text, palette, scenario, x, y);
    draw_options(canvas, text, palette, scenario, x, y);
    draw_controls(canvas, text, palette, x, y);
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn draw_trigger(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let fill = if scenario.preset_index == DISABLED_PRESET_INDEX {
        palette.panel
    } else {
        palette.surface
    };
    let border = if scenario.preset_index == PLACEHOLDER_PRESET_INDEX {
        palette.accent
    } else {
        palette.border
    };
    canvas.fill_rect(
        x + sm::TRIGGER_X,
        y + sm::TRIGGER_Y,
        sm::TRIGGER_WIDTH,
        sm::TRIGGER_HEIGHT,
        fill,
    );
    canvas.stroke_rect(
        x + sm::TRIGGER_X,
        y + sm::TRIGGER_Y,
        sm::TRIGGER_WIDTH,
        sm::TRIGGER_HEIGHT,
        border,
    );
    text.draw_centered(
        canvas,
        select_value(scenario),
        x + sm::TRIGGER_X + sm::TEXT_X,
        TextVerticalBox::new(y + sm::TRIGGER_Y, sm::TRIGGER_HEIGHT as f32),
        m::FONT_9,
        trigger_text(palette, scenario),
    );
}

pub(super) fn draw_options(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    if !select_open(scenario) {
        return;
    }
    canvas.fill_rect(
        x + sm::TRIGGER_X,
        y + sm::SELECT_OPTIONS_Y,
        sm::TRIGGER_WIDTH,
        sm::SELECT_OPTION_HEIGHT * sm::SELECT_OPTION_COUNT,
        palette.surface,
    );
    for (index, label) in ["Placeholder", "Light", "Dark", "System"]
        .into_iter()
        .enumerate()
    {
        let row_y = y + sm::SELECT_OPTIONS_Y + index * sm::SELECT_OPTION_HEIGHT;
        if selected_index(scenario) == Some(index) {
            canvas.fill_rect(
                x + sm::TRIGGER_X + sm::OPTION_ROW_INSET,
                row_y,
                sm::TRIGGER_WIDTH - sm::OPTION_ROW_WIDTH_REDUCTION,
                sm::SELECT_OPTION_HEIGHT,
                palette.accent,
            );
        }
        text.draw(
            canvas,
            label,
            x + sm::TRIGGER_X + sm::TEXT_X,
            row_y + m::PX_3,
            m::FONT_7,
            palette.text,
        );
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

pub(super) fn trigger_text(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if matches!(
        scenario.preset_index,
        PLACEHOLDER_PRESET_INDEX | DISABLED_PRESET_INDEX
    ) {
        return palette.muted;
    }
    palette.text
}

pub(super) fn status_action(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_action == "none" {
        return "action ready";
    }
    scenario.screen_state.last_action
}
