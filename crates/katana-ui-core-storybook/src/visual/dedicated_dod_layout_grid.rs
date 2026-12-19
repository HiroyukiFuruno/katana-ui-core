use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const GRID_SPAN_PRESET_INDEX: usize = 1;

const GRID_OVERFLOW_PRESET_INDEX: usize = 2;

const GRID_THEME_PRESET_INDEX: usize = 3;

const GRID_PAGE: &str = "grid";

const STAGE_X: usize = m::PX_16;

const STAGE_Y: usize = m::PX_36;

const STAGE_WIDTH: usize = m::PX_252;

const STAGE_HEIGHT: usize = m::PX_74;

const CELL_X: usize = m::PX_32;

const CELL_Y: usize = m::PX_44;

const CELL_WIDTH: usize = m::PX_48;

const CELL_HEIGHT: usize = m::PX_22;

const DEFAULT_GAP: usize = m::PX_8;

const THEME_GAP: usize = m::PX_14;

const LABEL_X: usize = m::PX_284;

const STATUS_Y: usize = m::PX_88;

const STATUS_WIDTH: usize = m::PX_92;

const STATUS_HEIGHT: usize = m::PX_18;

const STATUS_GAP: usize = m::PX_8;

const STATUS_TEXT_X: usize = m::PX_6;

const STATUS_TEXT_Y: usize = m::PX_4;

const GRID_BLOCK_COUNT: usize = 8;

const GRID_LABEL_COUNT: usize = 4;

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

fn status_labels(scenario: ScenarioContext<'_>) -> [&'static str; STATUS_LABEL_COUNT] {
    if scenario.screen_state.live.layout.is_page(GRID_PAGE) {
        return [
            scenario.screen_state.last_action,
            scenario.screen_state.last_event,
            scenario.screen_state.state_label,
        ];
    }
    if scenario.screen_state.has_settings_override() {
        return ["action grid", "event cell", "state override"];
    }
    ["action ready", "event ready", "state idle"]
}

#[cfg(test)]
mod tests {
    use super::status_labels;
    use crate::visual::render_context::ScenarioContext;
    use crate::visual::screen_state::StorybookScreenState;

    #[test]
    fn settings_override_is_reported_outside_the_active_page() {
        let state = StorybookScreenState {
            settings_revision: 1,
            ..StorybookScreenState::default()
        };

        assert_eq!(
            ["action grid", "event cell", "state override"],
            status_labels(ScenarioContext::for_test("other", 0, &state))
        );
    }
}

#[path = "dedicated_dod_layout_grid/grid_cell_width.rs"]
mod grid_cell_width;
pub(super) use grid_cell_width::grid;
