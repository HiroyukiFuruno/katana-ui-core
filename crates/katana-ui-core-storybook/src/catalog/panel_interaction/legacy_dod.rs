use super::legacy_dod_options::{
    option_state_summary, option_value, props_with_option, resolved_after_value,
};

use super::legacy_dod_specs::{LegacyDodSpec, legacy_dod_specs};

use crate::catalog::StoryExample;

#[path = "legacy_dod_banner_settings.rs"]
mod legacy_dod_banner_settings;

#[path = "legacy_dod_card_settings.rs"]
mod legacy_dod_card_settings;

#[path = "legacy_dod_chip_settings.rs"]
mod legacy_dod_chip_settings;

#[path = "legacy_dod_closeable_tab_strip_settings.rs"]
mod legacy_dod_closeable_tab_strip_settings;

#[path = "legacy_dod_collapsible_panel_settings.rs"]
mod legacy_dod_collapsible_panel_settings;

#[path = "legacy_dod_color_picker_settings.rs"]
mod legacy_dod_color_picker_settings;

#[path = "legacy_dod_command_palette_settings.rs"]
mod legacy_dod_command_palette_settings;

#[path = "legacy_dod_context_menu.rs"]
mod legacy_dod_context_menu;

#[path = "legacy_dod_diagnostics_settings.rs"]
mod legacy_dod_diagnostics_settings;

#[path = "legacy_dod_drag_settings.rs"]
mod legacy_dod_drag_settings;

#[path = "legacy_dod_empty_state_settings.rs"]
mod legacy_dod_empty_state_settings;

#[path = "legacy_dod_motion_settings.rs"]
mod legacy_dod_motion_settings;

#[path = "legacy_dod_overlay_settings.rs"]
mod legacy_dod_overlay_settings;

#[path = "legacy_dod_scroll_area_settings.rs"]
mod legacy_dod_scroll_area_settings;

#[path = "legacy_dod_search_control_strip_settings.rs"]
mod legacy_dod_search_control_strip_settings;

#[path = "legacy_dod_settings_list.rs"]
mod legacy_dod_settings_list;

#[path = "legacy_dod_shortcut_settings.rs"]
mod legacy_dod_shortcut_settings;

#[path = "legacy_dod_split_pane_settings.rs"]
mod legacy_dod_split_pane_settings;

#[path = "legacy_dod_startup_state_settings.rs"]
mod legacy_dod_startup_state_settings;

#[path = "legacy_dod_status_bar_settings.rs"]
mod legacy_dod_status_bar_settings;

#[path = "legacy_dod_text_area_settings.rs"]
mod legacy_dod_text_area_settings;

#[path = "legacy_dod_toast_stack_settings.rs"]
mod legacy_dod_toast_stack_settings;

#[path = "legacy_dod_toolbar_settings.rs"]
mod legacy_dod_toolbar_settings;

#[path = "legacy_dod_types.rs"]
mod legacy_dod_types;

#[path = "legacy_dod_window_control_settings.rs"]
mod legacy_dod_window_control_settings;

pub use legacy_dod_types::{
    BeforeAfterReport, LegacyUiMarkerReport, PresetDifferenceReport, SettingsMutationReport,
    TypedOptionMutationReport,
};

pub(crate) struct LegacyDodReports;

fn preset_difference(spec: &LegacyDodSpec) -> PresetDifferenceReport {
    let marker = ui_marker_name(Some(spec), spec.page);
    PresetDifferenceReport {
        page: spec.page.to_string(),
        ui_marker: marker.clone(),
        default_marker: format!("{marker}:default:{}", spec.presets[0]),
        interactive_marker: format!("{marker}:interactive:{}", spec.presets[1]),
        edge_marker: format!("{marker}:edge:{}", spec.presets[2]),
        theme_marker: format!("{marker}:theme:{}", spec.presets[3]),
    }
}

fn spec_for(page: &str) -> Option<&'static LegacyDodSpec> {
    legacy_dod_specs().find(|it| it.page == page)
}

fn fallback_option(page: &str) -> &'static str {
    if page == "context-menu" {
        return "context_menu.anchor";
    }
    "theme_id"
}

fn fallback_after(page: &str) -> &'static str {
    if page == "context-menu" {
        return "Pointer(192,128)";
    }
    "dark"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_optional_legacy_settings_report_accepts_an_empty_catalog() {
        let examples: Vec<StoryExample> = Vec::new();

        assert!(LegacyDodReports::settings_mutations(std::hint::black_box(&examples)).is_empty());
    }
}

#[path = "legacy_dod/settings_mutations_legacy.rs"]
mod settings_mutations_legacy;
use settings_mutations_legacy::ui_marker_name;
