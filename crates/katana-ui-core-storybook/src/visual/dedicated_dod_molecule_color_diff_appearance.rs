use super::{
    ALPHA_PRESET_INDEX, BLEND_PRESET_INDEX, COLOR_AREA_PRESET_INDEX, DISABLED_PRESET_INDEX,
    EYEDROPPER_PRESET_INDEX, HUE_PRESET_INDEX, OPEN_PRESET_INDEX, PANEL_SCALE_PRESET_INDEX, PICKED,
    READONLY_PRESET_INDEX, RGB_MODE_PRESET_INDEX, ScenarioContext, TITLE_PRESET_INDEX,
    TRIGGER_BORDER_PRESET_INDEX, TRIGGER_SIZE_PRESET_INDEX, VALUE_PRESET_INDEX, VisualPalette,
    common, m,
};

pub(super) struct ColorPickerAppearance {
    pub(super) preview_color: u32,
    pub(super) floating_panel_fill: u32,
    pub(super) size_marker_color: u32,
    pub(super) variant_color: u32,
    pub(super) variant_shadow: u32,
}

impl ColorPickerAppearance {
    pub(super) fn from(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Self {
        let preview_color = if scenario.screen_state.is_button_focused() {
            common::TOKEN
        } else if scenario.screen_state.preview_hovered {
            m::COLOR_HUE_CYAN
        } else if should_show_picked_color(scenario) {
            PICKED
        } else {
            palette.accent
        };
        Self {
            preview_color,
            floating_panel_fill: floating_panel_fill(palette, scenario),
            size_marker_color: size_marker_color(scenario, preview_color),
            variant_color: color_picker_variant_color(scenario.preset_index, palette),
            variant_shadow: color_picker_variant_shadow(scenario.preset_index, palette),
        }
    }
}

fn floating_panel_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if matches!(
        scenario.preset_index,
        OPEN_PRESET_INDEX | PANEL_SCALE_PRESET_INDEX
    ) {
        palette.panel
    } else {
        palette.surface
    }
}

fn size_marker_color(scenario: ScenarioContext<'_>, preview_color: u32) -> u32 {
    if scenario.preset_index == TRIGGER_SIZE_PRESET_INDEX {
        common::TOKEN
    } else {
        preview_color
    }
}

fn should_show_picked_color(scenario: ScenarioContext<'_>) -> bool {
    scenario
        .screen_state
        .live
        .color_picker
        .has_committed_color()
        || scenario.screen_state.has_settings_override()
        || matches!(
            scenario.preset_index,
            VALUE_PRESET_INDEX | COLOR_AREA_PRESET_INDEX | EYEDROPPER_PRESET_INDEX
        )
}

fn color_picker_variant_color(preset_index: usize, palette: &VisualPalette) -> u32 {
    match preset_index {
        VALUE_PRESET_INDEX => PICKED,
        OPEN_PRESET_INDEX => palette.panel,
        HUE_PRESET_INDEX => m::COLOR_HUE_ORANGE,
        ALPHA_PRESET_INDEX => common::PURPLE,
        BLEND_PRESET_INDEX => common::SUCCESS,
        COLOR_AREA_PRESET_INDEX => common::TOKEN,
        TRIGGER_SIZE_PRESET_INDEX => common::WARN,
        TITLE_PRESET_INDEX => palette.text,
        RGB_MODE_PRESET_INDEX => m::COLOR_HUE_CYAN,
        PANEL_SCALE_PRESET_INDEX => palette.accent,
        TRIGGER_BORDER_PRESET_INDEX => palette.border,
        EYEDROPPER_PRESET_INDEX => common::DANGER,
        READONLY_PRESET_INDEX | DISABLED_PRESET_INDEX => palette.muted,
        _ => common::DANGER,
    }
}

fn color_picker_variant_shadow(preset_index: usize, palette: &VisualPalette) -> u32 {
    match preset_index {
        ALPHA_PRESET_INDEX | DISABLED_PRESET_INDEX => palette.surface,
        OPEN_PRESET_INDEX | PANEL_SCALE_PRESET_INDEX => palette.panel,
        TRIGGER_BORDER_PRESET_INDEX | READONLY_PRESET_INDEX => palette.border,
        _ => common::WARN,
    }
}
