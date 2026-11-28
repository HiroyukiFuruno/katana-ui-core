use super::super::{StorybookInteractionSpec, spec};

pub(super) fn for_page(page: &str) -> Option<StorybookInteractionSpec> {
    surface_spec(page)
        .or_else(|| feedback_spec(page))
        .or_else(|| form_spec(page))
}

fn surface_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "card" => Some(spec(
            "card_click",
            "card_activated",
            "interaction.active",
            "true",
            "active=true",
        )),
        "list" => Some(spec(
            "list_select",
            "selection_changed",
            "interaction.selected_index",
            "1",
            "selected=1",
        )),
        "menu" => Some(spec(
            "menu_open",
            "menu_opened",
            "interaction.open",
            "true",
            "open=true",
        )),
        "context-menu" => Some(spec(
            "context_menu_open",
            "context_menu_opened",
            "context_menu.anchor",
            "Pointer(192,128)",
            "context_menu=open",
        )),
        "banner" => Some(spec(
            "banner_toggle_details",
            "banner_details_toggled",
            "banner.details_open",
            "true",
            "details_open=true",
        )),
        _ => None,
    }
}

fn feedback_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "toast-stack-manager" => Some(spec(
            "toast_enqueue_visible",
            "toast_shown",
            "toast_stack.position",
            "BottomEnd",
            "visible=1",
        )),
        "tooltip" => Some(spec(
            "tooltip_hover",
            "tooltip_opened",
            "interaction.hovered",
            "true",
            "hover=true",
        )),
        "modal" => Some(spec(
            "modal_escape",
            "modal_closed",
            "interaction.open",
            "false",
            "open=false",
        )),
        "tabs" => Some(spec(
            "add_tab",
            "closeable_tab_added",
            "tabs.add",
            "notes.md",
            "tabs.count=6 active=notes.md",
        )),
        "toolbar" => Some(spec(
            "tool_toggle",
            "tool_changed",
            "interaction.active",
            "true",
            "active=true",
        )),
        _ => None,
    }
}

fn form_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "form-field" => Some(spec(
            "field_validate",
            "validation_changed",
            "invalid",
            "true",
            "form_field.invalid=true",
        )),
        "breadcrumb" => Some(spec(
            "breadcrumb_click",
            "route_changed",
            "interaction.selected_index",
            "2",
            "route=2",
        )),
        "accordion" => Some(spec(
            "accordion_toggle",
            "accordion_changed",
            "interaction.open",
            "false",
            "open=false",
        )),
        "code-diff" => Some(spec(
            "diff_mode_switch",
            "diff_mode_changed",
            "interaction.value",
            "Split",
            "mode=split",
        )),
        "color-picker-rgba" => Some(spec(
            "color_drag",
            "rgba_changed",
            "color_swatch.selected_color",
            "rgba(64,128,255,204)",
            "rgba=accent",
        )),
        _ => None,
    }
}
