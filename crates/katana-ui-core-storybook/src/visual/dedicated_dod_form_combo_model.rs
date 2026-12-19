use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::selection_control_metrics as sm;

use super::selection_screen_state::ComboBoxContractState;

const OPEN_PRESET_INDEX: usize = 1;

const SELECTED_PRESET_INDEX: usize = 2;

const VALUE_PRESET_INDEX: usize = 3;

const PLACEHOLDER_PRESET_INDEX: usize = 4;

const DISABLED_PRESET_INDEX: usize = 5;

const READONLY_PRESET_INDEX: usize = 6;

const INPUT_VALUE_PRESET_INDEX: usize = 7;

const FILTER_PRESET_INDEX: usize = 8;

const FREE_INPUT_PRESET_INDEX: usize = 9;

const KEYBOARD_PRESET_INDEX: usize = 10;

const PLACEMENT_PRESET_INDEX: usize = 11;

const HIGHLIGHT_PRESET_INDEX: usize = 12;

const LONG_LIST_PRESET_INDEX: usize = 13;

const DISMISS_PRESET_INDEX: usize = 14;

const FRAMED_PRESET_INDEX: usize = 15;

const TRIGGER_SUMMARY_PRESET_INDEX: usize = 16;

const SELECT_ACTION_PRESET_INDEX: usize = 17;

const INVALID_PRESET_INDEX: usize = 18;

const SELECTED_OPTION_INDEX: usize = 1;

const LONG_OPTION_LABELS: [&str; 6] = ["One", "Two", "Three", "Four", "Five", "Six"];

const DEFAULT_OPTION_LABELS: [&str; 2] = ["One", "Two"];

const FILTERED_OPTION_LABELS: [&str; 1] = ["Two"];

const STATUS_ROW_COUNT: usize = 3;

pub(super) fn open(scenario: ScenarioContext<'_>) -> bool {
    scenario.screen_state.selection.combo_open
        || scenario.preset_index == OPEN_PRESET_INDEX
        || scenario.preset_index == FILTER_PRESET_INDEX
        || scenario.preset_index == KEYBOARD_PRESET_INDEX
        || scenario.preset_index == HIGHLIGHT_PRESET_INDEX
        || scenario.preset_index == LONG_LIST_PRESET_INDEX
}

pub(super) fn status_rows(scenario: ScenarioContext<'_>) -> [&'static str; STATUS_ROW_COUNT] {
    [
        status_or_default(scenario.screen_state.last_action, action_status(scenario)),
        status_or_default(scenario.screen_state.last_event, "event ready"),
        status_or_default(scenario.screen_state.state_label, state_status(scenario)),
    ]
}

fn status_or_default(value: &'static str, default_value: &'static str) -> &'static str {
    if matches!(value, "none" | "idle") {
        return default_value;
    }
    value
}

fn long_list(scenario: ScenarioContext<'_>) -> bool {
    scenario.preset_index == LONG_LIST_PRESET_INDEX
        || combo_contract(scenario).item_count > DEFAULT_OPTION_LABELS.len()
        || combo_contract(scenario).long_list
}

fn action_status(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == SELECT_ACTION_PRESET_INDEX || combo_contract(scenario).select_action
    {
        return "select callback";
    }
    if scenario.preset_index == DISMISS_PRESET_INDEX
        || combo_contract(scenario).outside_click_dismiss
    {
        return "dismiss ready";
    }
    "filter ready"
}

fn state_status(scenario: ScenarioContext<'_>) -> &'static str {
    if invalid(scenario) {
        return "invalid=true";
    }
    if disabled(scenario) {
        return "disabled=true";
    }
    if readonly(scenario) {
        return "readonly=true";
    }
    if scenario.preset_index == PLACEMENT_PRESET_INDEX || combo_contract(scenario).placement_above {
        return "placement=above";
    }
    if scenario.preset_index == FREE_INPUT_PRESET_INDEX || combo_contract(scenario).free_input {
        return "free_input=true";
    }
    "query=empty"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::visual::screen_state::StorybookScreenState;

    #[test]
    fn combo_applied_value_is_visible_without_a_selected_index() {
        let mut state = StorybookScreenState::default();
        state.selection.combo_contract.value_applied = true;
        let scenario = ScenarioContext::for_test("combo-box", 0, &state);

        assert_eq!("Two", input_value(scenario));
    }
}

#[path = "dedicated_dod_form_combo_model/input_option_index.rs"]
mod input_option_index;
use input_option_index::{combo_contract, disabled, invalid, readonly};
pub(super) use input_option_index::{
    filtered, framed, highlighted_index, input_border, input_fill, input_text_color, input_value,
    option_count, option_labels, options_y,
};
