use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common};

use super::dedicated_dod_form_binary_choice_chrome as choice_chrome;

pub(super) use super::dedicated_dod_form_binary_choice_layout::{
    BINARY_CHOICE_AREA_HEIGHT, CONTROL_TEXT_Y, checkbox_event_row_rect, checkbox_label_rect,
    checkbox_log_row_rect, checkbox_mark_rect, checkbox_reset_button_rect,
    checkbox_state_read_button_rect, checkbox_state_row_rect, checkbox_toggle_button_rect,
    radio_event_row_rect, radio_log_row_rect, radio_reset_button_rect, radio_select_button_rect,
    radio_state_read_button_rect, radio_state_row_rect, row_rect,
};

#[cfg(test)]
pub(super) use super::dedicated_dod_form_binary_choice_layout::{
    checkbox_row_rect, radio_label_rect, radio_mark_rect, radio_row_rect,
};

use super::dedicated_dod_form_choice_marks as choice_marks;

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::visual::screen_state::StorybookScreenState;

    #[test]
    fn checked_radio_without_explicit_selection_uses_the_first_item() {
        let mut state = StorybookScreenState::default();
        state.radio_state.checked = true;
        let scenario = ScenarioContext::for_test("radio", 0, &state);

        assert_eq!(Some(0), radio_selected_index(scenario));
    }
}

#[path = "dedicated_dod_form_binary_choice_live/radio_draw.rs"]
mod radio_draw;
pub(super) use radio_draw::radio;

#[path = "dedicated_dod_form_binary_choice_live/checkbox_draw_label.rs"]
mod checkbox_draw_label;
pub(super) use checkbox_draw_label::checkbox;
use checkbox_draw_label::{draw_status_row, event_label, radio_state_log_label};

#[cfg(test)]
use radio_draw::radio_selected_index;
