use super::{
    COMBO_OPTION_TEXT_Y_OFFSET, Canvas, FILTER_BADGE_HEIGHT, FILTER_BADGE_TEXT_X_OFFSET,
    FILTER_BADGE_TEXT_Y_OFFSET, FILTER_BADGE_WIDTH, FILTER_BADGE_X, FILTER_BADGE_Y, FRAME_GROW,
    FRAME_OUTSET, ScenarioContext, TextRenderer, TextVerticalBox, VisualPalette, combo_model,
    common, draw_controls, draw_status, m, sm,
};

pub(in super::super) fn combo_box(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::frame(canvas, text, palette, x, y, "ComboBox");
    draw_combo_frame(canvas, palette, scenario, x, y);
    draw_input(canvas, text, palette, scenario, x, y);
    draw_options(canvas, text, palette, scenario, x, y);
    draw_controls(canvas, text, palette, x, y);
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn draw_input(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    canvas.fill_rect(
        x + sm::TRIGGER_X,
        y + sm::TRIGGER_Y,
        sm::TRIGGER_WIDTH,
        sm::TRIGGER_HEIGHT,
        combo_model::input_fill(palette, scenario),
    );
    canvas.stroke_rect(
        x + sm::TRIGGER_X,
        y + sm::TRIGGER_Y,
        sm::TRIGGER_WIDTH,
        sm::TRIGGER_HEIGHT,
        combo_model::input_border(palette, scenario),
    );
    text.draw_centered(
        canvas,
        combo_model::input_value(scenario),
        x + sm::TRIGGER_X + sm::TEXT_X,
        TextVerticalBox::new(y + sm::TRIGGER_Y, sm::TRIGGER_HEIGHT as f32),
        m::FONT_9,
        combo_model::input_text_color(palette, scenario),
    );
    if combo_model::filtered(scenario) {
        draw_filter_badge(canvas, text, palette, x, y);
    }
}

pub(super) fn draw_filter_badge(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    x: usize,
    y: usize,
) {
    canvas.fill_rect(
        x + sm::TRIGGER_X + FILTER_BADGE_X,
        y + sm::TRIGGER_Y + FILTER_BADGE_Y,
        FILTER_BADGE_WIDTH,
        FILTER_BADGE_HEIGHT,
        palette.accent,
    );
    text.draw(
        canvas,
        "tw",
        x + sm::TRIGGER_X + FILTER_BADGE_X + FILTER_BADGE_TEXT_X_OFFSET,
        y + sm::TRIGGER_Y + FILTER_BADGE_Y + FILTER_BADGE_TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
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
    if !combo_model::open(scenario) {
        return;
    }
    let panel_y = y + combo_model::options_y(scenario);
    canvas.fill_rect(
        x + sm::TRIGGER_X,
        panel_y,
        sm::TRIGGER_WIDTH,
        sm::COMBO_OPTION_HEIGHT * combo_model::option_count(scenario),
        palette.surface,
    );
    for (index, label) in combo_model::option_labels(scenario).iter().enumerate() {
        let row_y = panel_y + index * sm::COMBO_OPTION_HEIGHT;
        if combo_model::highlighted_index(scenario) == Some(index) {
            canvas.fill_rect(
                x + sm::TRIGGER_X + sm::OPTION_ROW_INSET,
                row_y,
                sm::TRIGGER_WIDTH - sm::OPTION_ROW_WIDTH_REDUCTION,
                sm::COMBO_OPTION_HEIGHT,
                palette.selection,
            );
        }
        text.draw(
            canvas,
            label,
            x + sm::TRIGGER_X + sm::TEXT_X,
            row_y + COMBO_OPTION_TEXT_Y_OFFSET,
            m::FONT_8,
            palette.text,
        );
    }
}

pub(super) fn draw_combo_frame(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    if !combo_model::framed(scenario) {
        return;
    }
    canvas.stroke_rect(
        x + sm::TRIGGER_X - FRAME_OUTSET,
        y + sm::TRIGGER_Y - FRAME_OUTSET,
        sm::TRIGGER_WIDTH + FRAME_GROW,
        sm::TRIGGER_HEIGHT + FRAME_GROW,
        palette.hover_border,
    );
}
