use super::super::{StorybookInteractionSpec, spec};

pub(super) fn for_page(page: &str) -> Option<StorybookInteractionSpec> {
    input_spec(page)
        .or_else(|| overlay_spec(page))
        .or_else(|| selection_spec(page))
}

fn input_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "combo-box" => Some(spec(
            "combo_select",
            "combo_selected",
            "interaction.selected_index",
            "1",
            "selected=1",
        )),
        "command-palette" => Some(spec(
            "command_query_changed",
            "command_result_highlighted",
            "interaction.value",
            "theme",
            "highlighted=theme",
        )),
        "search-control-strip" => Some(spec(
            "search_query_changed",
            "search_query_changed",
            "search_control.query",
            "heading",
            "query=heading",
        )),
        "dynamic-array-editor" => Some(spec(
            "array_add",
            "array_changed",
            "interaction.value",
            "3 rows",
            "rows=3",
        )),
        "menu-button" => Some(spec(
            "menu_button_open",
            "menu_button_opened",
            "interaction.open",
            "true",
            "open=true",
        )),
        _ => None,
    }
}

fn overlay_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "modal-overlay" => Some(spec(
            "overlay_close",
            "overlay_closed",
            "interaction.open",
            "false",
            "open=false",
        )),
        "notification-toast" => Some(spec(
            "toast_dismiss",
            "toast_dismissed",
            "interaction.open",
            "false",
            "visible=false",
        )),
        "popover" => Some(spec(
            "popover_open",
            "popover_opened",
            "interaction.open",
            "true",
            "open=true",
        )),
        "hover-card" => Some(spec(
            "hover_card_open",
            "hover_card_opened",
            "interaction.open",
            "true",
            "open=true",
        )),
        "search-box" => Some(spec(
            "search_submit",
            "search_submitted",
            "text_entry.submit_on_enter",
            "true",
            "submitted=true",
        )),
        _ => None,
    }
}

fn selection_spec(page: &str) -> Option<StorybookInteractionSpec> {
    match page {
        "segmented-toggle" => Some(spec(
            "segment_select",
            "segmented_toggle_selected",
            "interaction.selected_index",
            "1",
            "segment=1",
        )),
        "select-box" => Some(spec(
            "select_option",
            "select_box_selected",
            "interaction.open",
            "false",
            "selected=true",
        )),
        "selection-list" => Some(spec(
            "selection_list_select_row",
            "select_box_selected",
            "interaction.selected_index",
            "2",
            "single=2 multi=none focus=2",
        )),
        "side-menu" => Some(spec(
            "side_menu_select",
            "select_box_selected",
            "interaction.selected_index",
            "1",
            "route=1 focus=1",
        )),
        "status-bar" => Some(spec(
            "status_bar_segment_popover",
            "status_bar_popover_opened",
            "status_bar.open_popover",
            "branch",
            "open_popover=branch",
        )),
        _ => None,
    }
}
