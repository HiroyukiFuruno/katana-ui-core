use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::dedicated_dod_status;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const PANEL: u32 = 0x20242c;

const REMOVED: u32 = 0x5a2328;

const ADDED: u32 = 0x244d31;

const UNCHANGED: u32 = 0x2d2d30;

const CODE_DIFF_SLOT_COUNT: usize = 7;

const WHITESPACE_PRESET_INDEX: usize = 1;

const DIRECTION_PRESET_INDEX: usize = 2;

const CONTEXT_PRESET_INDEX: usize = 3;

const ITEM_COUNT_PRESET_INDEX: usize = 4;

const SCROLL_SYNC_PRESET_INDEX: usize = 5;

const LANGUAGE_PRESET_INDEX: usize = 6;

const SURFACE_TOKEN_X: usize = 338;

const SURFACE_TOKEN_Y: usize = 20;

const SURFACE_TOKEN_WIDTH: usize = 140;

const SURFACE_TOKEN_HEIGHT: usize = 18;

fn draw_surface_token(canvas: &mut Canvas, palette: &VisualPalette, x: usize, y: usize) {
    let token = Rect::new(
        x + SURFACE_TOKEN_X,
        y + SURFACE_TOKEN_Y,
        SURFACE_TOKEN_WIDTH,
        SURFACE_TOKEN_HEIGHT,
    );
    common::fill(canvas, token, palette.surface);
    common::outline(canvas, palette, token);
}

fn item_count_texts(palette: &VisualPalette) -> [TextSpec; CODE_DIFF_SLOT_COUNT] {
    [
        TextSpec::new(m::PX_24, m::PX_36, m::FONT_7, palette.text, " fn render()"),
        TextSpec::new(m::PX_24, m::PX_50, m::FONT_7, palette.text, "- old line"),
        TextSpec::new(m::PX_24, m::PX_64, m::FONT_7, palette.text, "+ new line"),
        TextSpec::new(
            m::PX_24,
            m::PX_76,
            m::FONT_8,
            palette.muted,
            "item_count=3 compact preview",
        ),
        TextSpec::new(m::PX_24, m::PX_88, m::FONT_7, palette.text, "old"),
        TextSpec::new(m::PX_112, m::PX_88, m::FONT_7, palette.text, "new"),
        TextSpec::new(m::PX_204, m::PX_88, m::FONT_7, palette.muted, "char range"),
    ]
}

#[path = "dedicated_dod_molecule_code_diff/blocks_split_code.rs"]
mod blocks_split_code;
pub(super) use blocks_split_code::code_diff;
