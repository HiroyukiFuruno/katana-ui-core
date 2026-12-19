use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common};

pub(super) use super::dedicated_dod_form_selection_list_layout::{
    selection_list_keyboard_next_button_rect, selection_list_multi_toggle_button_rect,
    selection_list_reset_button_rect, selection_list_select_row_button_rect,
    selection_list_state_read_button_rect,
};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::selection_control_metrics as sm;

use super::text::TextRenderer;

const ROW_LABELS: [&str; sm::SELECTION_LIST_ROW_COUNT] = ["First", "Second", "Third", "Fourth"];

const CONTROL_BUTTON_GAP: usize = 8;

const ITEMS_PRESET_INDEX: usize = 0;

const SELECT_PRESET_INDEX: usize = 1;

const MULTI_PRESET_INDEX: usize = 2;

const THEME_PRESET_INDEX: usize = 3;

const VIRTUAL_PRESET_INDEX: usize = 4;

const SELECTED_ROW_INDEX: usize = 1;

const MULTI_FOCUS_INDEX: usize = 2;

const MULTI_PRESET_MASK: u8 = 0b0101;

const MULTI_MARK_X_OFFSET: usize = 146;

const MULTI_MARK_Y_OFFSET: usize = 4;

const MULTI_MARK_SIZE: usize = 6;

#[cfg(test)]
mod tests {
    use super::{selection_list_focus_index, selection_list_multi_mask};
    use crate::visual::render_context::ScenarioContext;
    use crate::visual::screen_state::StorybookScreenState;

    #[test]
    fn live_selection_list_prefers_state_and_accepts_unknown_presets() {
        let mut state = StorybookScreenState::default();
        state.selection.selection_list_multi_mask = 0b1010;
        let scenario = ScenarioContext::for_test("selection-list", usize::MAX, &state);

        assert_eq!(0b1010, selection_list_multi_mask(scenario));
        assert_eq!(None, selection_list_focus_index(scenario));
    }
}

#[path = "dedicated_dod_form_selection_list_live/status_draw.rs"]
mod status_draw;
use status_draw::{draw_controls, draw_status};

#[path = "dedicated_dod_form_selection_list_live/list_selection_draw.rs"]
mod list_selection_draw;
pub(super) use list_selection_draw::selection_list;

#[cfg(test)]
use list_selection_draw::{selection_list_focus_index, selection_list_multi_mask};
