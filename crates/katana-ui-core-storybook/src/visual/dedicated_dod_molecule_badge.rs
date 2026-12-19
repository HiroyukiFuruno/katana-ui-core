use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, ChipSpec};

use super::dedicated_dod_metrics as m;

use super::layout_metrics::LayoutRect;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const PASSIVE_STATUS_PRESET: usize = 1;

const SMALL_SIZE_PRESET: usize = 2;

const THEME_BADGE_PRESET: usize = 3;

const LEADING_ICON_PRESET: usize = 4;

const FILLED_VARIANT_PRESET: usize = 5;

const STATUS_X: usize = 18;

const STATUS_Y: usize = 96;

const STATUS_WIDTH: usize = 96;

const STATUS_HEIGHT: usize = 18;

const STATUS_GAP: usize = 8;

const STATUS_TEXT_X: usize = 7;

const STATUS_TEXT_Y: usize = 5;

const BADGE_CHIP_COUNT: usize = 6;

const NEUTRAL_CHIP_INDEX: usize = 0;

const ACCENT_CHIP_INDEX: usize = 1;

const DANGER_CHIP_INDEX: usize = 2;

const WARNING_CHIP_INDEX: usize = 3;

const SUCCESS_CHIP_INDEX: usize = 4;

const ICON_CHIP_INDEX: usize = 5;

fn draw_status(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let rows = [
        action_label(scenario),
        event_label(scenario),
        state_label(scenario),
    ];
    for (index, row) in rows.into_iter().enumerate() {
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
            row_x + STATUS_TEXT_X,
            y + STATUS_Y + STATUS_TEXT_Y,
            m::FONT_7,
            palette.muted,
        );
    }
}

fn state_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == PASSIVE_STATUS_PRESET {
        return "use Chip";
    }
    if scenario.preset_index == LEADING_ICON_PRESET {
        return "leading_icon=dot";
    }
    if scenario.preset_index == FILLED_VARIANT_PRESET {
        return "variant=filled";
    }
    if scenario.screen_state.state_label == "idle" {
        return "state=ready";
    }
    scenario.screen_state.state_label
}

#[path = "dedicated_dod_molecule_badge/chip_fill_badge.rs"]
mod chip_fill_badge;
pub(super) use chip_fill_badge::badge;
#[cfg(test)]
pub(super) use chip_fill_badge::badge_chip_rects_for_test;
use chip_fill_badge::{action_label, event_label};
