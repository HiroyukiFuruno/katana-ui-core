use super::super::dedicated_dod_common::ChipSpec;

use super::super::dedicated_dod_form_input_live_layout::{
    CHIP_LABEL_COUNT, FIELD_HEIGHT, FIELD_WIDTH, FIELD_Y, text_input_text_clip_width,
    text_input_text_x,
};

use super::super::dedicated_dod_form_input_live_values::{
    input_value, search_value, status_action, status_event, status_state,
};

use super::super::text::TextVerticalBox;

use super::dedicated_dod_form_input_live_text_input_chrome::{
    TextInputChrome, chrome_for_preset, draw_leading_slot, draw_trailing_icon_buttons,
};

use super::{
    Canvas, LABEL_SIZE, STATUS_TEXT_X, STATUS_TEXT_Y, ScenarioContext, TextRenderer, VisualPalette,
    common, m, text_input_chip_rects, text_input_status_rects,
};

use super::{INPUT_INVALID_PRESET_INDEX, INPUT_THEME_PRESET_INDEX};

use super::{
    dedicated_dod_form_input_live_caret, dedicated_dod_form_input_live_text_input_clear,
    search_field_rect,
};

const INPUT_CLEAR_ACTION_PRESET_INDEX: usize = 12;

pub(super) fn search_field(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let value = search_value(scenario);
    draw_input_field(
        canvas,
        text,
        palette,
        TextInputFieldSpec {
            scenario,
            x,
            y,
            value,
            chrome: TextInputChrome::search(),
        },
    );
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
    for (rect, row) in text_input_status_rects(x, y).into_iter().zip(rows) {
        canvas.fill_rect(rect.x, rect.y, rect.width, rect.height, palette.panel);
        canvas.stroke_rect(rect.x, rect.y, rect.width, rect.height, palette.border);
        text.draw(
            canvas,
            row,
            rect.x + STATUS_TEXT_X,
            rect.y + STATUS_TEXT_Y,
            m::FONT_8,
            palette.muted,
        );
    }
}

pub(super) fn draw_search_chips(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    x: usize,
    y: usize,
) {
    draw_chips(canvas, text, palette, x, y, ["regex", "word", "case"]);
}

#[derive(Clone, Copy)]
struct TextInputFieldSpec<'a> {
    scenario: ScenarioContext<'a>,
    x: usize,
    y: usize,
    value: &'a str,
    chrome: TextInputChrome,
}

fn draw_chips(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    x: usize,
    y: usize,
    labels: [&'static str; CHIP_LABEL_COUNT],
) {
    let rects = text_input_chip_rects(x, y);
    common::draw_chips(
        canvas,
        text,
        palette,
        x,
        y,
        &[
            ChipSpec::new(
                rects[0].x - x,
                rects[0].y - y,
                rects[0].width,
                rects[0].height,
                labels[0],
                palette.accent,
            ),
            ChipSpec::new(
                rects[1].x - x,
                rects[1].y - y,
                rects[1].width,
                rects[1].height,
                labels[1],
                palette.panel,
            ),
            ChipSpec::new(
                rects[2].x - x,
                rects[2].y - y,
                rects[2].width,
                rects[2].height,
                labels[2],
                palette.code_background,
            ),
        ],
    );
}

#[path = "dedicated_dod_form_input_live_text_input/input_draw_field.rs"]
mod input_draw_field;
use input_draw_field::draw_input_field;
pub(super) use input_draw_field::input;
