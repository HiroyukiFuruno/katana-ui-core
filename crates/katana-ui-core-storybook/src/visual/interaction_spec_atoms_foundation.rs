use super::super::{StorybookInteractionSpec, spec};

pub(super) fn for_page(page: &str) -> Option<StorybookInteractionSpec> {
    appearance_spec(page).or_else(|| animation_spec(page))
}

fn appearance_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "theme-tokens" => Some(spec(
            "theme_switch",
            "theme_changed",
            "theme.id",
            "light",
            "theme=light",
        )),
        "text" => Some(spec(
            "style_apply",
            "text_style_changed",
            "text.role",
            "heading",
            "role=heading",
        )),
        "icon" => Some(spec(
            "icon_select",
            "icon_changed",
            "icon.svg_source",
            "custom-svg",
            "svg=custom",
        )),
        "chip" => Some(spec(
            "chip_dismiss",
            "chip_dismissed",
            "chip.dismissible",
            "true",
            "dismissed=true",
        )),
        _ => None,
    }
}

fn animation_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "loading-dots" => Some(spec(
            "animation_tick",
            "loading_phase_changed",
            "loading.reduced_motion",
            "true",
            "phase=1",
        )),
        "spinner" => Some(spec(
            "spinner_tick",
            "spinner_phase_changed",
            "loading.animation_state",
            "Paused",
            "phase=paused",
        )),
        "progress-bar" => Some(spec(
            "progress_change",
            "progress_changed",
            "progress.percent",
            "82",
            "percent=82",
        )),
        _ => None,
    }
}
