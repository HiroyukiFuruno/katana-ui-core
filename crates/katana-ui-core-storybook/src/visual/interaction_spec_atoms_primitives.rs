use super::super::super::{StorybookInteractionSpec, spec};

pub(super) fn for_page(page: &str) -> Option<StorybookInteractionSpec> {
    state_spec(page).or_else(|| visual_spec(page))
}

fn state_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "badge" => Some(spec(
            "badge_passive",
            "none",
            "status.severity",
            "Danger",
            "use Chip for dismiss",
        )),
        "divider" => Some(spec(
            "divider_resize",
            "divider_changed",
            "size",
            "Inset",
            "inset=true",
        )),
        "spacer" => Some(spec(
            "spacer_resize",
            "spacer_changed",
            "size",
            "Large",
            "gap=large",
        )),
        "key-cap" => Some(spec(
            "shortcut_detect",
            "shortcut_matched",
            "shortcut.platform",
            "macos",
            "platform=macos",
        )),
        _ => None,
    }
}

fn visual_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "skeleton" => Some(spec(
            "reduced_motion_toggle",
            "skeleton_animation_changed",
            "skeleton.animation",
            "None",
            "reduced_motion=true",
        )),
        "color-swatch" => Some(spec(
            "color_select",
            "color_changed",
            "color_swatch.selected_color",
            "rgba(64,128,255,1)",
            "color=accent",
        )),
        "toggle" => Some(spec(
            "toggle_change",
            "toggle_changed",
            "checked",
            "true",
            "checked=true",
        )),
        "slide-control" => Some(spec(
            "slide_drag",
            "slide_changed",
            "interaction.value",
            "64",
            "value=64",
        )),
        _ => None,
    }
}
