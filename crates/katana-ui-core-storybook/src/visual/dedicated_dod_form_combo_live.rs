use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common};

pub(super) use super::dedicated_dod_form_combo_layout::{
    combo_filter_button_rect, combo_reset_button_rect, combo_select_button_rect,
    combo_state_read_button_rect,
};

use super::dedicated_dod_form_combo_model as combo_model;

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::selection_control_metrics as sm;

use super::text::{TextRenderer, TextVerticalBox};

const FILTER_BADGE_X: usize = 62;

const FILTER_BADGE_Y: usize = 7;

const FILTER_BADGE_WIDTH: usize = 28;

const FILTER_BADGE_HEIGHT: usize = 10;

const FILTER_BADGE_TEXT_X_OFFSET: usize = 5;

const FILTER_BADGE_TEXT_Y_OFFSET: usize = 2;

const COMBO_OPTION_TEXT_Y_OFFSET: usize = 5;

const CONTROL_BUTTON_GAP: usize = 8;

const CONTROL_TEXT_Y: usize = 6;

const FRAME_OUTSET: usize = 4;

const FRAME_GROW: usize = FRAME_OUTSET * 2;

fn draw_status(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    for (index, row) in combo_model::status_rows(scenario).into_iter().enumerate() {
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

fn draw_controls(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    x: usize,
    y: usize,
) {
    for (rect, label) in [
        (combo_state_read_button_rect(x, y), "read"),
        (combo_filter_button_rect(x, y), "filter"),
        (combo_select_button_rect(x, y), "select"),
        (combo_reset_button_rect(x, y), "reset"),
    ] {
        canvas.fill_rect(rect.x, rect.y, rect.width, rect.height, palette.surface);
        canvas.stroke_rect(rect.x, rect.y, rect.width, rect.height, palette.border);
        text.draw(
            canvas,
            label,
            rect.x + CONTROL_BUTTON_GAP,
            rect.y + CONTROL_TEXT_Y,
            m::FONT_8,
            palette.text,
        );
    }
}

#[path = "dedicated_dod_form_combo_live/draw_combo.rs"]
mod draw_combo;
pub(super) use draw_combo::combo_box;
