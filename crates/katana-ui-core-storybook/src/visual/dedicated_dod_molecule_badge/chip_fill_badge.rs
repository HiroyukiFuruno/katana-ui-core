use super::{
    ACCENT_CHIP_INDEX, BADGE_CHIP_COUNT, Canvas, ChipSpec, DANGER_CHIP_INDEX,
    FILLED_VARIANT_PRESET, ICON_CHIP_INDEX, LEADING_ICON_PRESET, LayoutRect, NEUTRAL_CHIP_INDEX,
    PASSIVE_STATUS_PRESET, SMALL_SIZE_PRESET, SUCCESS_CHIP_INDEX, ScenarioContext,
    THEME_BADGE_PRESET, TextRenderer, VisualPalette, WARNING_CHIP_INDEX, common, draw_status, m,
};

pub(in super::super) fn badge(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::frame(canvas, text, palette, x, y, "Badge tone grid");
    common::draw_chips(canvas, text, palette, x, y, &chips(palette, scenario));
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn chips(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [ChipSpec; BADGE_CHIP_COUNT] {
    chip_specs(palette, scenario)
}

pub(super) fn chip_specs(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [ChipSpec; BADGE_CHIP_COUNT] {
    let rects = chip_rects(scenario.preset_index);
    let leading_icon = if scenario.preset_index == LEADING_ICON_PRESET {
        "◆ icon"
    } else {
        "● icon"
    };

    [
        neutral_chip(rects[NEUTRAL_CHIP_INDEX], palette, scenario),
        accent_chip(rects[ACCENT_CHIP_INDEX], palette, scenario),
        danger_chip(rects[DANGER_CHIP_INDEX], scenario),
        warning_chip(rects[WARNING_CHIP_INDEX]),
        success_chip(rects[SUCCESS_CHIP_INDEX]),
        icon_chip(rects[ICON_CHIP_INDEX], leading_icon, palette, scenario),
    ]
}

pub(super) fn neutral_chip(
    rect: LayoutRect,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> ChipSpec {
    chip(rect, "neutral", neutral_fill(palette, scenario))
}

pub(super) fn accent_chip(
    rect: LayoutRect,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> ChipSpec {
    chip(rect, "accent", accent_fill(palette, scenario))
}

pub(super) fn danger_chip(rect: LayoutRect, scenario: ScenarioContext<'_>) -> ChipSpec {
    chip(rect, "danger", danger_fill(scenario))
}

pub(super) fn warning_chip(rect: LayoutRect) -> ChipSpec {
    chip(rect, "warning", common::WARN)
}

pub(super) fn success_chip(rect: LayoutRect) -> ChipSpec {
    chip(rect, "success", common::SUCCESS)
}

pub(super) fn icon_chip(
    rect: LayoutRect,
    label: &'static str,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> ChipSpec {
    chip(rect, label, icon_fill(palette, scenario))
}

pub(super) fn chip(rect: LayoutRect, label: &'static str, fill: u32) -> ChipSpec {
    ChipSpec::new(rect.x, rect.y, rect.width, rect.height, label, fill)
}

pub(super) fn chip_rects(preset_index: usize) -> [LayoutRect; BADGE_CHIP_COUNT] {
    let compact = preset_index == SMALL_SIZE_PRESET;
    let width = if compact { m::PX_80 } else { m::PX_94 };
    let height = if compact { m::PX_18 } else { m::PX_20 };
    let second_x = if compact { m::PX_104 } else { m::PX_118 };
    let third_x = if compact { m::PX_190 } else { m::PX_222 };
    let second_y = if compact { m::PX_60 } else { m::PX_64 };
    [
        LayoutRect::new(m::PX_14, m::PX_36, width, height),
        LayoutRect::new(second_x, m::PX_36, width, height),
        LayoutRect::new(third_x, m::PX_36, width, height),
        LayoutRect::new(m::PX_14, second_y, width, height),
        LayoutRect::new(second_x, second_y, width, height),
        LayoutRect::new(third_x, second_y, width, height),
    ]
}

#[cfg(test)]
pub(in super::super) fn badge_chip_rects_for_test(
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) -> [LayoutRect; BADGE_CHIP_COUNT] {
    chip_rects(scenario.preset_index)
        .map(|rect| LayoutRect::new(x + rect.x, y + rect.y, rect.width, rect.height))
}

pub(super) fn neutral_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.has_widget_action() || scenario.preset_index == PASSIVE_STATUS_PRESET {
        return common::DANGER;
    }
    if scenario.preset_index == THEME_BADGE_PRESET {
        return palette.surface;
    }
    palette.panel
}

pub(super) fn accent_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == THEME_BADGE_PRESET || scenario.preset_index == FILLED_VARIANT_PRESET
    {
        return common::TOKEN;
    }
    palette.accent
}

pub(super) fn danger_fill(scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == FILLED_VARIANT_PRESET {
        return common::SUCCESS;
    }
    common::DANGER
}

pub(super) fn icon_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == LEADING_ICON_PRESET {
        return common::SUCCESS;
    }
    if scenario.preset_index == THEME_BADGE_PRESET {
        return palette.text;
    }
    common::PURPLE
}

pub(super) fn action_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_action == "none" {
        return "badge_passive";
    }
    scenario.screen_state.last_action
}

pub(super) fn event_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_event == "none" {
        return "event none";
    }
    scenario.screen_state.last_event
}
