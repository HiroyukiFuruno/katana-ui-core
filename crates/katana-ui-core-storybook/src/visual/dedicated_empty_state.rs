use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::dedicated_empty_state_style::{
    alignment_marker_x, body_label, heading_label, illustration_fill, panel_fill, primary_fill,
    secondary_fill, status_label,
};

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

pub(super) const EMPTY_STATE_X: usize = 32;

pub(super) const EMPTY_STATE_Y: usize = 30;

const EMPTY_STATE_WIDTH: usize = 286;

const EMPTY_STATE_HEIGHT: usize = 86;

const ILLUSTRATION_X: usize = 142;

const ILLUSTRATION_Y: usize = 44;

const ILLUSTRATION_SIZE: usize = 28;

const HEADING_X: usize = 86;

const HEADING_Y: usize = 78;

const BODY_X: usize = 82;

const BODY_Y: usize = 94;

const PRIMARY_X: usize = 82;

const PRIMARY_Y: usize = 124;

const PRIMARY_WIDTH: usize = 70;

const SECONDARY_X: usize = 162;

const SECONDARY_Y: usize = 124;

const SECONDARY_WIDTH: usize = 76;

const ACTION_HEIGHT: usize = 20;

const ALIGNMENT_MARKER_Y: usize = 112;

const ALIGNMENT_MARKER_WIDTH: usize = 84;

const ALIGNMENT_MARKER_HEIGHT: usize = 4;

const STATUS_X: usize = 338;

const STATUS_Y: usize = 92;

const STATUS_WIDTH: usize = 140;

const STATUS_HEIGHT: usize = 20;

const SURFACE_TOKEN_X: usize = 338;

const SURFACE_TOKEN_Y: usize = 34;

const SURFACE_TOKEN_WIDTH: usize = 140;

const SURFACE_TOKEN_HEIGHT: usize = 18;

const TEXT_X_OFFSET: usize = 8;

const ACTION_TEXT_Y_OFFSET: usize = 6;

const STATUS_TEXT_Y_OFFSET: usize = 6;

const TOKEN_TEXT_Y_OFFSET: usize = 5;

const BLOCK_COUNT: usize = 8;

const LABEL_COUNT: usize = 7;

fn secondary_action_spec(palette: &VisualPalette) -> TextSpec {
    TextSpec::new(
        SECONDARY_X + TEXT_X_OFFSET,
        SECONDARY_Y + ACTION_TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
        "docs",
    )
}

fn surface_token_spec(palette: &VisualPalette) -> TextSpec {
    TextSpec::new(
        SURFACE_TOKEN_X + TEXT_X_OFFSET,
        SURFACE_TOKEN_Y + TOKEN_TEXT_Y_OFFSET,
        m::FONT_7,
        palette.muted,
        "surface token",
    )
}

fn status_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    TextSpec::new(
        STATUS_X + TEXT_X_OFFSET,
        STATUS_Y + STATUS_TEXT_Y_OFFSET,
        m::FONT_7,
        palette.muted,
        status_label(scenario),
    )
}

fn contract_spec(palette: &VisualPalette) -> TextSpec {
    TextSpec::new(
        EMPTY_STATE_X + TEXT_X_OFFSET,
        EMPTY_STATE_Y + TOKEN_TEXT_Y_OFFSET,
        m::FONT_7,
        palette.muted,
        "empty content contract",
    )
}

#[path = "dedicated_empty_state/block_spec_empty.rs"]
mod block_spec_empty;
pub(super) use block_spec_empty::empty_state;
