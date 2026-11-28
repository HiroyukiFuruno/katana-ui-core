use super::super::super::{StorybookInteractionSpec, spec};

pub(super) fn for_page(page: &str) -> Option<StorybookInteractionSpec> {
    button_spec(page).or_else(|| text_entry_spec(page))
}

fn button_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "button" => Some(spec(
            "button_press",
            "button_clicked",
            "variant",
            "Outline",
            "pressed=true",
        )),
        "text-button" => Some(spec(
            "text_button_press",
            "text_button_clicked",
            "tone",
            "Danger",
            "pressed=true",
        )),
        "svg-button" => Some(spec(
            "svg_button_press",
            "svg_button_clicked",
            "variant",
            "Icon",
            "pressed=true",
        )),
        "icon-text-button" => Some(spec(
            "icon_text_button_press",
            "icon_text_button_clicked",
            "button.icon_position",
            "trailing",
            "pressed=true",
        )),
        _ => None,
    }
}

fn text_entry_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "text-input" => Some(spec(
            "input_commit",
            "text_committed",
            "interaction.value",
            "typed 日本語",
            "value=typed",
        )),
        "text-area" => Some(spec(
            "text_area_type",
            "text_area_changed",
            "text_area.resize_enabled",
            "true",
            "resize=true",
        )),
        "checkbox" => Some(spec(
            "checkbox_toggle",
            "checked_changed",
            "checked",
            "true",
            "before=false after=true",
        )),
        "radio" => Some(spec(
            "radio_select",
            "radio_selected",
            "checked",
            "true",
            "before=false after=true",
        )),
        _ => None,
    }
}
