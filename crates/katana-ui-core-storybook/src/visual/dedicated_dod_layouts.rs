use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const ROW_ALIGN_PRESET_INDEX: usize = 1;

const ROW_OVERFLOW_PRESET_INDEX: usize = 2;

const ROW_THEME_PRESET_INDEX: usize = 3;

const ROW_PAGE: &str = "row";

const TRACK_X: usize = m::PX_16;

const TRACK_Y: usize = m::PX_38;

const TRACK_WIDTH: usize = m::PX_252;

const TRACK_HEIGHT: usize = m::PX_38;

const ITEM_Y: usize = m::PX_48;

const ITEM_WIDTH: usize = m::PX_54;

const ITEM_HEIGHT: usize = m::PX_18;

const ITEM_GAP: usize = m::PX_8;

const WIDE_ITEM_WIDTH: usize = m::PX_88;

const LABEL_X: usize = m::PX_284;

const STATUS_Y: usize = m::PX_88;

const STATUS_WIDTH: usize = m::PX_92;

const STATUS_HEIGHT: usize = m::PX_18;

const STATUS_GAP: usize = m::PX_8;

const STATUS_TEXT_X: usize = m::PX_6;

const STATUS_TEXT_Y: usize = m::PX_4;

const ROW_BLOCK_COUNT: usize = 5;

const ROW_LABEL_COUNT: usize = 4;

const STATUS_LABEL_COUNT: usize = 3;

fn status_labels(scenario: ScenarioContext<'_>) -> [&'static str; STATUS_LABEL_COUNT] {
    if scenario.screen_state.live.layout.is_page(ROW_PAGE) {
        return [
            scenario.screen_state.last_action,
            scenario.screen_state.last_event,
            scenario.screen_state.state_label,
        ];
    }
    if scenario.screen_state.has_settings_override() {
        return ["action layout", "event changed", "state override"];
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
            ["action layout", "event changed", "state override"],
            status_labels(ScenarioContext::for_test("other", 0, &state))
        );
    }
}

#[path = "dedicated_dod_layouts/row_preset.rs"]
mod row_preset;
pub(super) use row_preset::row;
