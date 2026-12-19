use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const FLEX_PRESET_INDEX: usize = 1;

const DENSE_PRESET_INDEX: usize = 2;

const THEME_PRESET_INDEX: usize = 3;

const STAGE_X: usize = m::PX_16;

const STAGE_Y: usize = m::PX_36;

const STAGE_WIDTH: usize = m::PX_252;

const STAGE_HEIGHT: usize = m::PX_68;

const ITEM_X: usize = m::PX_40;

const ITEM_Y: usize = m::PX_56;

const ITEM_WIDTH: usize = m::PX_48;

const ITEM_HEIGHT: usize = m::PX_24;

const FIXED_GAP: usize = m::PX_24;

const FLEX_GAP: usize = m::PX_64;

const DENSE_GAP: usize = m::PX_10;

const LABEL_X: usize = m::PX_284;

const STATUS_Y: usize = m::PX_88;

const STATUS_WIDTH: usize = m::PX_92;

const STATUS_HEIGHT: usize = m::PX_18;

const STATUS_GAP: usize = m::PX_8;

const STATUS_TEXT_X: usize = m::PX_6;

const STATUS_TEXT_Y: usize = m::PX_4;

const SPACER_BLOCK_COUNT: usize = 6;

const SPACER_LABEL_COUNT: usize = 4;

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

#[path = "dedicated_dod_atom_spacer/spacer_gap_rect.rs"]
mod spacer_gap_rect;
#[cfg(test)]
pub(super) use spacer_gap_rect::gap_rect_for_test;
pub(super) use spacer_gap_rect::spacer;
use spacer_gap_rect::status_labels;
