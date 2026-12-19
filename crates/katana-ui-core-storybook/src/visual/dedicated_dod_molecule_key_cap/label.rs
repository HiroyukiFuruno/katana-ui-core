use super::{
    COMBO_PRESET, Canvas, ChipSpec, NON_MACOS_PRESET, STATUS_GAP, STATUS_HEIGHT, STATUS_WIDTH,
    STATUS_Y, ScenarioContext, THEME_PRESET, TextRenderer, VisualPalette, common, m,
};

pub(super) fn inactive_platform_fill(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> u32 {
    if scenario.preset_index == NON_MACOS_PRESET {
        return palette.accent;
    }
    if scenario.screen_state.has_widget_action() {
        return palette.panel;
    }
    if scenario.preset_index == THEME_PRESET {
        return palette.text;
    }
    palette.surface
}

pub(super) fn draw_status(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::draw_chips(
        canvas,
        text,
        palette,
        x,
        y,
        &[
            ChipSpec::new(
                m::PX_18,
                STATUS_Y,
                STATUS_WIDTH,
                STATUS_HEIGHT,
                action_label(scenario),
                common::SUCCESS,
            ),
            ChipSpec::new(
                m::PX_18 + STATUS_WIDTH + STATUS_GAP,
                STATUS_Y,
                STATUS_WIDTH,
                STATUS_HEIGHT,
                event_label(scenario),
                common::TOKEN,
            ),
            ChipSpec::new(
                m::PX_18 + (STATUS_WIDTH + STATUS_GAP) * 2,
                STATUS_Y,
                STATUS_WIDTH,
                STATUS_HEIGHT,
                state_label(scenario),
                palette.accent,
            ),
        ],
    );
}

pub(super) fn action_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_action == "none" {
        return "shortcut ready";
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
    if scenario.preset_index == COMBO_PRESET {
        return "combo=shown";
    }
    if scenario.preset_index == NON_MACOS_PRESET {
        return "platform=nonmac";
    }
    if scenario.preset_index == THEME_PRESET {
        return "theme=key";
    }
    if scenario.screen_state.state_label == "idle" {
        return "platform=ready";
    }
    scenario.screen_state.state_label
}
