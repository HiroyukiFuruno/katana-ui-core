use super::{
    A11Y_PRESET, ANIMATION_PRESET, ASPECT_RATIO_PRESET, LAST_LINE_RATIO_PRESET,
    LINE_THICKNESS_PRESET, RADIUS_PRESET, REDUCED_MOTION_PRESET, SHAPE_PRESET, SIZE_PRESET,
    ScenarioContext, TEXT_LINES_PRESET, TONE_PRESET, VisualPalette, common, m,
};

pub(super) fn primary_height(scenario: ScenarioContext<'_>) -> usize {
    match scenario.preset_index {
        LINE_THICKNESS_PRESET => m::PX_24,
        ASPECT_RATIO_PRESET => m::PX_28,
        _ => m::PX_18,
    }
}

pub(super) fn secondary_width(scenario: ScenarioContext<'_>) -> usize {
    match scenario.preset_index {
        TEXT_LINES_PRESET => m::PX_198,
        LAST_LINE_RATIO_PRESET => m::PX_118,
        REDUCED_MOTION_PRESET => m::PX_150,
        A11Y_PRESET => m::PX_206,
        _ => m::PX_174,
    }
}

pub(super) fn secondary_height(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == LINE_THICKNESS_PRESET {
        return m::PX_18;
    }
    m::PX_12
}

pub(super) fn tertiary_width(scenario: ScenarioContext<'_>) -> usize {
    match scenario.preset_index {
        SHAPE_PRESET => m::PX_104,
        LAST_LINE_RATIO_PRESET => m::PX_88,
        SIZE_PRESET => m::PX_214,
        RADIUS_PRESET => m::PX_188,
        _ => m::PX_142,
    }
}

pub(super) fn tertiary_height(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == LINE_THICKNESS_PRESET {
        return m::PX_16;
    }
    m::PX_10
}

pub(super) fn avatar_size(scenario: ScenarioContext<'_>) -> usize {
    match scenario.preset_index {
        SHAPE_PRESET => m::PX_52,
        RADIUS_PRESET => m::PX_60,
        _ => m::PX_44,
    }
}

pub(super) fn status_width(scenario: ScenarioContext<'_>) -> usize {
    match scenario.preset_index {
        ANIMATION_PRESET => m::PX_128,
        A11Y_PRESET => m::PX_150,
        ASPECT_RATIO_PRESET => m::PX_92,
        _ => m::PX_110,
    }
}

pub(super) fn primary_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.has_settings_override() || scenario.screen_state.has_widget_action() {
        return common::SUCCESS;
    }
    match scenario.preset_index {
        TONE_PRESET => palette.accent,
        RADIUS_PRESET => common::WARN,
        ASPECT_RATIO_PRESET => common::PURPLE,
        _ => palette.surface,
    }
}

pub(super) fn secondary_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == REDUCED_MOTION_PRESET {
        return palette.panel;
    }
    if scenario.preset_index == ANIMATION_PRESET {
        return common::TOKEN;
    }
    if scenario.preset_index == A11Y_PRESET {
        return common::SUCCESS;
    }
    palette.surface
}

pub(super) fn tertiary_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == TEXT_LINES_PRESET {
        return common::PURPLE;
    }
    if scenario.preset_index == LINE_THICKNESS_PRESET {
        return common::WARN;
    }
    palette.surface
}

pub(super) fn avatar_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == SHAPE_PRESET {
        return palette.accent;
    }
    palette.panel
}

pub(super) fn status_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    match scenario.preset_index {
        TONE_PRESET | RADIUS_PRESET => common::TOKEN,
        A11Y_PRESET => common::SUCCESS,
        _ => palette.accent,
    }
}

pub(super) fn shape_label(scenario: ScenarioContext<'_>) -> &'static str {
    match scenario.preset_index {
        SHAPE_PRESET => "shape=circle",
        TEXT_LINES_PRESET => "text lines=3",
        LAST_LINE_RATIO_PRESET => "last line=62%",
        LINE_THICKNESS_PRESET => "line thickness=12",
        SIZE_PRESET => "size=fill",
        ASPECT_RATIO_PRESET => "aspect=16:9",
        _ => "shape=text",
    }
}
