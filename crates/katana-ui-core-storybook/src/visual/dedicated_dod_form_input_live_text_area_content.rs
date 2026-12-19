use super::ScenarioContext;

use super::dedicated_dod_form_input_live_text_area_chrome as chrome;

use super::dedicated_dod_form_input_live_text_area_slots as slots;

const TEXT_AREA_LINE_COUNT: usize = 4;

const TEXT_AREA_STATUS_ROW_COUNT: usize = 3;

const NEWLINE_PRESET_INDEX: usize = 1;

const WRAP_PRESET_INDEX: usize = 2;

const VALUE_PRESET_INDEX: usize = 13;

const PLACEHOLDER_PRESET_INDEX: usize = 14;

const FONT_ROLE_PRESET_INDEX: usize = 15;

const DISABLED_PRESET_INDEX: usize = 16;

const READONLY_PRESET_INDEX: usize = 17;

const INVALID_PRESET_INDEX: usize = 18;

const MIN_ROWS_PRESET_INDEX: usize = 19;

const MAX_ROWS_PRESET_INDEX: usize = 20;

const IME_PRESET_INDEX: usize = 21;

const LEADING_SLOT_RESERVED_PRESET_INDEX: usize = 22;

const TRAILING_SLOT_RESERVED_PRESET_INDEX: usize = 23;

pub(super) fn status_rows(
    scenario: ScenarioContext<'_>,
) -> [&'static str; TEXT_AREA_STATUS_ROW_COUNT] {
    if matches!(
        scenario.screen_state.last_event,
        "text_area_scroll_changed" | "text_area_resized"
    ) {
        return [
            scenario.screen_state.last_action,
            scenario.screen_state.last_event,
            scenario.screen_state.state_label,
        ];
    }
    match scenario.preset_index {
        chrome::RESIZE_PRESET_INDEX => ["resize=true", "default false", "option on"],
        chrome::VERTICAL_SCROLL_PRESET_INDEX => ["scroll-y on", "bar hidden", "wrap=true"],
        chrome::HORIZONTAL_SCROLL_PRESET_INDEX => ["scroll-x on", "bar hidden", "wrap=false"],
        chrome::TAB_BEHAVIOR_PRESET_INDEX => ["tab behavior", "MoveFocus", "InsertTab"],
        chrome::VERTICAL_SCROLLBAR_PRESET_INDEX => ["scroll-y on", "bar visible", "display=true"],
        chrome::HORIZONTAL_SCROLLBAR_PRESET_INDEX => ["scroll-x on", "bar visible", "display=true"],
        slots::TEXT_AREA_LEADING_SVG_PRESET_INDEX => ["leading svg", "source=external", "slot"],
        slots::TEXT_AREA_TRAILING_BUTTONS_PRESET_INDEX => {
            ["trailing buttons", "callbacks", "svg icons"]
        }
        slots::TEXT_AREA_CLEAR_ACTION_PRESET_INDEX => ["clear action", "UiClearAction", "visible"],
        VALUE_PRESET_INDEX => ["value", "typed", "state"],
        PLACEHOLDER_PRESET_INDEX => ["placeholder", "visible", "empty"],
        FONT_ROLE_PRESET_INDEX => ["font role", "monospace", "token"],
        DISABLED_PRESET_INDEX => ["disabled", "true", "blocked"],
        READONLY_PRESET_INDEX => ["readonly", "true", "blocked"],
        INVALID_PRESET_INDEX => ["invalid", "true", "danger"],
        MIN_ROWS_PRESET_INDEX => ["min rows", "3", "layout"],
        MAX_ROWS_PRESET_INDEX => ["max rows", "8", "layout"],
        IME_PRESET_INDEX => ["ime", "disabled", "composition"],
        LEADING_SLOT_RESERVED_PRESET_INDEX => ["leading slot", "reserved", "no icon"],
        TRAILING_SLOT_RESERVED_PRESET_INDEX => ["trailing slot", "reserved", "no button"],
        _ if scenario
            .screen_state
            .text_area_uses_live_value_for(scenario.selected_instance_id) =>
        {
            [
                scenario.screen_state.last_action,
                scenario.screen_state.last_event,
                scenario.screen_state.state_label,
            ]
        }
        _ => ["wrap=true", "resize=false", "scroll=false"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::visual::screen_state::StorybookScreenState;

    #[test]
    fn line_count_uses_the_selected_instance_live_value() {
        let mut state = StorybookScreenState::default();
        state.set_text_area_value_for_test("textarea.secondary", "one\ntwo\nthree");

        assert_eq!(3, line_count(0, &state, "textarea.secondary"));
        state.set_text_area_value_for_test("textarea.secondary", "");
        assert_eq!(1, line_count(0, &state, "textarea.secondary"));
    }
}

#[path = "dedicated_dod_form_input_live_text_area_content/rows_lines.rs"]
mod rows_lines;
pub(super) use rows_lines::{content_lines, line_count, visible_lines};
