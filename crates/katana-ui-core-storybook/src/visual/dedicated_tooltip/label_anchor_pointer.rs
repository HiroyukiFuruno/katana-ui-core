use super::{
    ANCHOR_HEIGHT, ANCHOR_WIDTH, ANCHOR_X, ANCHOR_Y, EDGE_ANCHOR_X, EDGE_PRESET_INDEX, LayoutRect,
    PAGE, POINTER_HEIGHT, POINTER_WIDTH, ScenarioContext, VisualPalette, bubble_fill,
    bubble_visible, is_open, m, preview_detail,
};

pub(in super::super) fn anchor_hit_rect(preset_index: usize) -> LayoutRect {
    let component = preview_detail::component_action_hit_rect(PAGE);
    let local_x = if preset_index == EDGE_PRESET_INDEX {
        EDGE_ANCHOR_X
    } else {
        ANCHOR_X
    };
    LayoutRect::new(
        component.x + local_x,
        component.y + ANCHOR_Y,
        ANCHOR_WIDTH,
        ANCHOR_HEIGHT,
    )
}

pub(super) fn pointer_width(scenario: ScenarioContext<'_>) -> usize {
    if bubble_visible(scenario) {
        return POINTER_WIDTH;
    }
    m::PX_0
}

pub(super) fn pointer_height(scenario: ScenarioContext<'_>) -> usize {
    if bubble_visible(scenario) {
        return POINTER_HEIGHT;
    }
    m::PX_0
}

pub(super) fn pointer_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if !bubble_visible(scenario) {
        return palette.panel;
    }
    if is_open(scenario) {
        return palette.accent;
    }
    bubble_fill(palette, scenario)
}

pub(super) fn anchor_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.has_settings_override() {
        return palette.accent;
    }
    if scenario.preset_index == EDGE_PRESET_INDEX {
        return palette.panel;
    }
    palette.surface
}

pub(super) fn bubble_text(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if !bubble_visible(scenario) {
        return palette.panel;
    }
    if is_open(scenario) {
        return palette.background;
    }
    palette.text
}

pub(super) fn anchor_text(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.has_settings_override() {
        return palette.background;
    }
    palette.text
}

pub(super) fn bubble_label(scenario: ScenarioContext<'_>) -> &'static str {
    if !bubble_visible(scenario) {
        return "";
    }
    if scenario.preset_index == EDGE_PRESET_INDEX {
        return "edge placement";
    }
    if is_open(scenario) {
        return "hover open";
    }
    "top hover"
}

pub(super) fn action_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_action == "none" {
        return "action ready";
    }
    scenario.screen_state.last_action
}

pub(super) fn event_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_event == "none" {
        return "event ready";
    }
    scenario.screen_state.last_event
}

pub(super) fn state_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.state_label == "idle" {
        return "hover=false";
    }
    scenario.screen_state.state_label
}
