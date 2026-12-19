use super::{
    PROGRESS_CHANGED_PERCENT, PROGRESS_DEFAULT_PERCENT, PROGRESS_EMPTY_PERCENT,
    PROGRESS_EMPTY_PRESET, PROGRESS_MAX_PERCENT, PROGRESS_THEME_PRESET, REDUCED_MOTION_PRESET,
    SEGMENT_COUNT_PRESET, SIZE_PRESET, ScenarioContext, TONE_PRESET, VisualPalette, common,
    core_progress_props, m, progress_has_segment_count_preset, progress_has_speed_preset,
    progress_segment_motion_snapshot,
};

pub(super) fn progress_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == PROGRESS_THEME_PRESET {
        return common::TOKEN;
    }
    if scenario.preset_index == TONE_PRESET {
        return common::SUCCESS;
    }
    palette.accent
}

pub(super) fn track_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == PROGRESS_THEME_PRESET
        || scenario.preset_index == REDUCED_MOTION_PRESET
    {
        return palette.panel;
    }
    palette.surface
}

pub(super) fn indeterminate_track_width(scenario: ScenarioContext<'_>) -> usize {
    if shows_indeterminate_segment(scenario) {
        return m::PX_244;
    }
    m::PX_0
}

pub(super) fn segment_x(scenario: ScenarioContext<'_>) -> usize {
    progress_segment_motion_snapshot(scenario)
        .map(|it| it.x)
        .unwrap_or(m::PX_22)
}

pub(super) fn shows_indeterminate_segment(scenario: ScenarioContext<'_>) -> bool {
    progress_segment_motion_snapshot(scenario).is_some()
}

pub(super) fn segment_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if core_progress_props(scenario)
        .loading_indicator
        .reduced_motion
    {
        return common::SUCCESS;
    }
    if scenario.preset_index == SEGMENT_COUNT_PRESET {
        return common::PURPLE;
    }
    palette.accent
}

pub(super) fn percent_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == PROGRESS_EMPTY_PRESET {
        return "0%";
    }
    let props = core_progress_props(scenario);
    if !props.determinate {
        return "indeterminate";
    }
    percent_label_for_value(props.progress_percent)
}

pub(super) fn percent_label_for_value(percent: u8) -> &'static str {
    match percent {
        PROGRESS_EMPTY_PERCENT => "0%",
        PROGRESS_DEFAULT_PERCENT => "65%",
        PROGRESS_CHANGED_PERCENT => "82%",
        PROGRESS_MAX_PERCENT => "99%",
        _ => "changed%",
    }
}

pub(super) fn state_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.has_progress_state() {
        return scenario.screen_state.state_label;
    }
    if scenario.preset_index == PROGRESS_EMPTY_PRESET {
        return "empty progress";
    }
    if scenario.preset_index == PROGRESS_THEME_PRESET {
        return "theme track token";
    }
    let props = core_progress_props(scenario);
    if progress_has_speed_preset(&props) {
        return "speed=96ms";
    }
    if progress_has_segment_count_preset(&props) {
        return "segments=5";
    }
    if props.loading_indicator.reduced_motion {
        return "reduced motion";
    }
    if scenario.preset_index == TONE_PRESET {
        return "tone=accent";
    }
    if scenario.preset_index == SIZE_PRESET {
        return "size=large";
    }
    "determinate / indeterminate"
}
