use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const VERTICAL_PRESET_INDEX: usize = 1;

const INSET_PRESET_INDEX: usize = 2;

const THEME_PRESET_INDEX: usize = 3;

const STAGE_X: usize = m::PX_16;

const STAGE_Y: usize = m::PX_36;

const STAGE_WIDTH: usize = m::PX_252;

const STAGE_HEIGHT: usize = m::PX_68;

const LINE_X: usize = m::PX_38;

const LINE_Y: usize = m::PX_66;

const LINE_WIDTH: usize = m::PX_190;

const LINE_HEIGHT: usize = m::PX_2;

const VERTICAL_LINE_X: usize = m::PX_142;

const VERTICAL_LINE_HEIGHT: usize = m::PX_50;

const INSET_X: usize = m::PX_70;

const INSET_WIDTH: usize = m::PX_128;

const LABEL_X: usize = m::PX_284;

const STATUS_Y: usize = m::PX_88;

const STATUS_WIDTH: usize = m::PX_92;

const STATUS_HEIGHT: usize = m::PX_18;

const STATUS_GAP: usize = m::PX_8;

const STATUS_TEXT_X: usize = m::PX_6;

const STATUS_TEXT_Y: usize = m::PX_4;

const DIVIDER_BLOCK_COUNT: usize = 5;

const DIVIDER_LABEL_COUNT: usize = 4;

const STATUS_LABEL_COUNT: usize = 3;

fn draw_status(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    for (index, label) in status_labels(scenario).into_iter().enumerate() {
        let row_x = x + STAGE_X + index * (STATUS_WIDTH + STATUS_GAP);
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
            label,
            row_x + STATUS_TEXT_X,
            y + STATUS_Y + STATUS_TEXT_Y,
            m::FONT_7,
            palette.muted,
        );
    }
}

#[path = "dedicated_dod_atom_divider/divider_line_labels.rs"]
mod divider_line_labels;
pub(super) use divider_line_labels::divider;
#[cfg(test)]
pub(super) use divider_line_labels::line_rect_for_test;
use divider_line_labels::status_labels;
