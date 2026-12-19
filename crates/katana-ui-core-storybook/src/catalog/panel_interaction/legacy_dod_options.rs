#[path = "legacy_dod_context_menu_options.rs"]
mod legacy_dod_context_menu_options;

use katana_ui_core::render_model::{UiAnimationState, UiProps, UiSize, UiTone, UiVariant};

const INVALID_USIZE_SETTING: usize = 0;

const INVALID_U32_SETTING: u32 = 0;

const INVALID_U8_SETTING: u8 = 0;

pub(super) fn resolved_after_value(
    _option: &str,
    value_type: &str,
    configured: &str,
    before: &str,
) -> String {
    if configured != before {
        return configured.to_string();
    }
    match value_type {
        "bool" => toggled_bool(before),
        "usize" => changed_usize(before),
        "u8" => changed_u8(before),
        "ThemeId" => alternate_text(before, "dark", "light"),
        "UiVariant" => alternate_text(before, "Icon", "Outline"),
        "UiTone" => alternate_text(before, "Danger", "Success"),
        "AnimationState" => alternate_text(before, "Paused", "Running"),
        "TriggerSize" => alternate_text(before, "large", "small"),
        "Ratio" => alternate_text(before, "0.64", "0.42"),
        "DiffMode" => alternate_text(before, "Split", "Inline"),
        _ => format!("{configured}-override"),
    }
}

fn toggled_bool(before: &str) -> String {
    if before == "true" {
        "false".to_string()
    } else {
        "true".to_string()
    }
}

fn changed_usize(before: &str) -> String {
    if before == "0" {
        "1".to_string()
    } else {
        "0".to_string()
    }
}

fn changed_u8(before: &str) -> String {
    if before == "64" {
        "80".to_string()
    } else {
        "64".to_string()
    }
}

fn alternate_text(before: &str, configured: &str, replacement: &str) -> String {
    if before == configured {
        replacement.to_string()
    } else {
        configured.to_string()
    }
}

fn size(value: &str) -> UiSize {
    match value {
        "x-small" => UiSize::XSmall,
        "small" | "Small" => UiSize::Small,
        "large" | "Large" => UiSize::Large,
        "x-large" | "XLarge" => UiSize::XLarge,
        "medium" | "Medium" => UiSize::Medium,
        _ => UiSize::Medium,
    }
}

#[cfg(test)]
#[path = "legacy_dod_options/tests.rs"]
mod tests;

#[path = "legacy_dod_options/option_parse_state.rs"]
mod option_parse_state;
pub(super) use option_parse_state::{option_state_summary, option_value, props_with_option};
