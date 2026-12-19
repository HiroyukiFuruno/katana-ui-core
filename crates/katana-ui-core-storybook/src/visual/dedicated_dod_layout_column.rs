use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const COLUMN_ALIGN_PRESET_INDEX: usize = 1;

const COLUMN_OVERFLOW_PRESET_INDEX: usize = 2;

const COLUMN_THEME_PRESET_INDEX: usize = 3;

const COLUMN_PAGE: &str = "column";

const TRACK_X: usize = m::PX_16;

const TRACK_Y: usize = m::PX_38;

const TRACK_WIDTH: usize = m::PX_252;

const TRACK_HEIGHT: usize = m::PX_38;

const COLUMN_ITEM_X: usize = m::PX_40;

const ITEM_WIDTH: usize = m::PX_54;

const ITEM_HEIGHT: usize = m::PX_18;

const ITEM_GAP: usize = m::PX_8;

const TALL_ITEM_HEIGHT: usize = m::PX_26;

const LABEL_X: usize = m::PX_284;

const STATUS_Y: usize = m::PX_88;

const STATUS_WIDTH: usize = m::PX_92;

const STATUS_HEIGHT: usize = m::PX_18;

const STATUS_GAP: usize = m::PX_8;

const STATUS_TEXT_X: usize = m::PX_6;

const STATUS_TEXT_Y: usize = m::PX_4;

const COLUMN_BLOCK_COUNT: usize = 5;

const COLUMN_LABEL_COUNT: usize = 4;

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
        let row_x = x + TRACK_X + index * (STATUS_WIDTH + STATUS_GAP);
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
            ["action layout", "event changed", "state override"],
            status_labels(ScenarioContext::for_test("other", 0, &state))
        );
    }
}

#[path = "dedicated_dod_layout_column/column_labels_preset.rs"]
mod column_labels_preset;
pub(super) use column_labels_preset::column;
use column_labels_preset::status_labels;
