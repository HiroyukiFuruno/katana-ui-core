use super::{
    ComboBoxContractState, DEFAULT_OPTION_LABELS, DISABLED_PRESET_INDEX, FILTER_PRESET_INDEX,
    FILTERED_OPTION_LABELS, FRAMED_PRESET_INDEX, FREE_INPUT_PRESET_INDEX, HIGHLIGHT_PRESET_INDEX,
    INPUT_VALUE_PRESET_INDEX, INVALID_PRESET_INDEX, KEYBOARD_PRESET_INDEX, LONG_OPTION_LABELS,
    PLACEHOLDER_PRESET_INDEX, PLACEMENT_PRESET_INDEX, READONLY_PRESET_INDEX,
    SELECT_ACTION_PRESET_INDEX, SELECTED_OPTION_INDEX, SELECTED_PRESET_INDEX, ScenarioContext,
    TRIGGER_SUMMARY_PRESET_INDEX, VALUE_PRESET_INDEX, VisualPalette, long_list, sm,
};

pub(in super::super) fn input_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    let contract = combo_contract(scenario);
    if disabled(scenario) {
        return palette.panel;
    }
    if scenario.screen_state.is_button_focused() {
        return palette.selection;
    }
    if scenario.screen_state.preview_hovered {
        return palette.background;
    }
    if scenario.preset_index == FRAMED_PRESET_INDEX
        || contract.framed
        || scenario.preset_index == PLACEMENT_PRESET_INDEX
        || contract.placement_above
    {
        return palette.background;
    }
    palette.surface
}

pub(in super::super) fn input_border(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> u32 {
    if scenario.screen_state.is_button_focused() {
        return palette.accent;
    }
    if scenario.screen_state.preview_hovered {
        return palette.hover_border;
    }
    if invalid(scenario) {
        return palette.accent;
    }
    if framed(scenario) {
        return palette.hover_border;
    }
    palette.border
}

pub(in super::super) fn input_text_color(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> u32 {
    if disabled(scenario)
        || readonly(scenario)
        || scenario.preset_index == PLACEHOLDER_PRESET_INDEX
        || combo_contract(scenario).placeholder_visible
    {
        return palette.muted;
    }
    palette.text
}

pub(in super::super) fn input_value(scenario: ScenarioContext<'_>) -> &'static str {
    let contract = combo_contract(scenario);
    if scenario.preset_index == TRIGGER_SUMMARY_PRESET_INDEX || contract.trigger_summary {
        return "Two selected";
    }
    if disabled(scenario) {
        return "Disabled";
    }
    if readonly(scenario) {
        return "Readonly";
    }
    if scenario.preset_index == PLACEHOLDER_PRESET_INDEX || contract.placeholder_visible {
        return "Search commands...";
    }
    if selected_index(scenario) == Some(SELECTED_OPTION_INDEX) {
        return "Two";
    }
    if contract.value_applied {
        return "Two";
    }
    if scenario.preset_index == FREE_INPUT_PRESET_INDEX || contract.free_input {
        return "custom value";
    }
    if filtered(scenario) {
        return "tw";
    }
    "Type command"
}

pub(in super::super) fn option_labels(scenario: ScenarioContext<'_>) -> &'static [&'static str] {
    if filtered(scenario) {
        return &FILTERED_OPTION_LABELS;
    }
    if long_list(scenario) {
        return &LONG_OPTION_LABELS;
    }
    &DEFAULT_OPTION_LABELS
}

pub(in super::super) fn filtered(scenario: ScenarioContext<'_>) -> bool {
    scenario.screen_state.selection.combo_filtered
        || scenario.screen_state.selection.combo_contract.filter_result
        || scenario.screen_state.selection.combo_contract.input_value
        || scenario.preset_index == INPUT_VALUE_PRESET_INDEX
        || scenario.preset_index == FILTER_PRESET_INDEX
}

pub(in super::super) fn option_count(scenario: ScenarioContext<'_>) -> usize {
    option_labels(scenario).len()
}

pub(in super::super) fn framed(scenario: ScenarioContext<'_>) -> bool {
    scenario.preset_index == FRAMED_PRESET_INDEX || combo_contract(scenario).framed
}

pub(in super::super) fn options_y(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == PLACEMENT_PRESET_INDEX || combo_contract(scenario).placement_above {
        return 0;
    }
    sm::COMBO_OPTIONS_Y
}

pub(in super::super) fn highlighted_index(scenario: ScenarioContext<'_>) -> Option<usize> {
    if scenario.preset_index == HIGHLIGHT_PRESET_INDEX
        || scenario.preset_index == KEYBOARD_PRESET_INDEX
        || combo_contract(scenario).keyboard_navigation
    {
        return Some(SELECTED_OPTION_INDEX);
    }
    combo_contract(scenario).highlighted_index
}

pub(super) fn selected_index(scenario: ScenarioContext<'_>) -> Option<usize> {
    if scenario
        .screen_state
        .selection
        .combo_selected_index
        .is_some()
    {
        return scenario.screen_state.selection.combo_selected_index;
    }
    if matches!(
        scenario.preset_index,
        SELECTED_PRESET_INDEX
            | VALUE_PRESET_INDEX
            | TRIGGER_SUMMARY_PRESET_INDEX
            | SELECT_ACTION_PRESET_INDEX
    ) {
        return Some(SELECTED_OPTION_INDEX);
    }
    None
}

pub(super) fn combo_contract(scenario: ScenarioContext<'_>) -> ComboBoxContractState {
    scenario.screen_state.selection.combo_contract
}

pub(super) fn disabled(scenario: ScenarioContext<'_>) -> bool {
    scenario.preset_index == DISABLED_PRESET_INDEX || combo_contract(scenario).disabled
}

pub(super) fn readonly(scenario: ScenarioContext<'_>) -> bool {
    scenario.preset_index == READONLY_PRESET_INDEX || combo_contract(scenario).readonly
}

pub(super) fn invalid(scenario: ScenarioContext<'_>) -> bool {
    scenario.preset_index == INVALID_PRESET_INDEX || combo_contract(scenario).invalid
}
