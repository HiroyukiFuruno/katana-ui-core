use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const STACK_Z_PRESET_INDEX: usize = 1;

const STACK_OVERLAY_PRESET_INDEX: usize = 2;

const STACK_THEME_PRESET_INDEX: usize = 3;

const STACK_PAGE: &str = "stack";

const STAGE_X: usize = m::PX_16;

const STAGE_Y: usize = m::PX_36;

const STAGE_WIDTH: usize = m::PX_252;

const STAGE_HEIGHT: usize = m::PX_74;

const CARD_X: usize = m::PX_42;

const CARD_Y: usize = m::PX_62;

const CARD_WIDTH: usize = m::PX_112;

const CARD_HEIGHT: usize = m::PX_34;

const DEFAULT_OFFSET: usize = m::PX_10;

const THEME_OFFSET: usize = m::PX_18;

const LABEL_X: usize = m::PX_284;

const STATUS_Y: usize = m::PX_88;

const STATUS_WIDTH: usize = m::PX_92;

const STATUS_HEIGHT: usize = m::PX_18;

const STATUS_GAP: usize = m::PX_8;

const STATUS_TEXT_X: usize = m::PX_6;

const STATUS_TEXT_Y: usize = m::PX_4;

const STACK_BLOCK_COUNT: usize = 6;

const STACK_LABEL_COUNT: usize = 4;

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
            ["action stack", "event z-order", "state override"],
            status_labels(ScenarioContext::for_test("other", 0, &state))
        );
    }
}

#[path = "dedicated_dod_layout_stack/stack_labels_color.rs"]
mod stack_labels_color;
pub(super) use stack_labels_color::stack;
use stack_labels_color::status_labels;
