use super::{
    Canvas, DedicatedPageRequest, dedicated_attachment_chip, dedicated_chip, dedicated_chip_group,
    dedicated_context_menu, dedicated_diagnostics_list, dedicated_dod_atom_divider,
    dedicated_dod_atom_spacer, dedicated_dod_atoms, dedicated_dod_forms, dedicated_dod_molecules,
    dedicated_empty_state, dedicated_foundation_panel, dedicated_list, dedicated_modal,
    dedicated_notification_toast, dedicated_search_control_strip, dedicated_settings_list,
    dedicated_tooltip,
};

pub(super) fn foundation(canvas: &mut Canvas, request: DedicatedPageRequest<'_>) -> bool {
    let DedicatedPageRequest {
        text,
        page,
        node,
        palette,
        scenario,
        x,
        y,
        ..
    } = request;
    match page {
        "panel" => dedicated_foundation_panel::draw(canvas, text, node, palette, scenario, x, y),
        "theme-tokens" => dedicated_dod_atoms::theme(canvas, text, palette, scenario, x, y),
        "text" => dedicated_dod_atoms::text_grid(canvas, text, palette, scenario, x, y),
        "icon" => dedicated_dod_atoms::icon_grid(canvas, text, palette, scenario, x, y),
        "divider" => dedicated_dod_atom_divider::divider(canvas, text, palette, scenario, x, y),
        "spacer" => dedicated_dod_atom_spacer::spacer(canvas, text, palette, scenario, x, y),
        "loading-dots" => dedicated_dod_atoms::loading_dots(canvas, text, palette, scenario, x, y),
        "spinner" => dedicated_dod_atoms::spinner(canvas, text, palette, scenario, x, y),
        "progress-bar" => dedicated_dod_atoms::progress(canvas, text, palette, scenario, x, y),
        "skeleton" => dedicated_dod_atoms::skeleton(canvas, text, palette, scenario, x, y),
        "button" => {
            dedicated_dod_atoms::button_matrix(canvas, text, palette, scenario, x, y, "Button");
        }
        "text-button" => {
            dedicated_dod_atoms::button_matrix(canvas, text, palette, scenario, x, y, "TextButton");
        }
        "svg-button" => {
            dedicated_dod_atoms::button_matrix(canvas, text, palette, scenario, x, y, "SvgButton");
        }
        _ => return false,
    }
    true
}

pub(super) fn buttons(canvas: &mut Canvas, request: DedicatedPageRequest<'_>) -> bool {
    let DedicatedPageRequest {
        text,
        page,
        palette,
        scenario,
        x,
        y,
        ..
    } = request;
    match page {
        "icon-text-button" => {
            dedicated_dod_atoms::button_matrix(
                canvas,
                text,
                palette,
                scenario,
                x,
                y,
                "IconTextButton",
            );
        }
        "toggle" => dedicated_dod_atoms::toggle(canvas, text, palette, scenario, x, y),
        "segmented-toggle" => dedicated_dod_forms::segmented(canvas, text, palette, scenario, x, y),
        "select-box" => dedicated_dod_forms::select_box(canvas, text, palette, scenario, x, y),
        "combo-box" => dedicated_dod_forms::combo_box(canvas, text, palette, scenario, x, y),
        "color-swatch" => dedicated_dod_atoms::swatch(canvas, text, palette, scenario, x, y),
        "slide-control" => {
            dedicated_dod_atoms::slide_control(canvas, text, palette, scenario, x, y)
        }
        "text-input" => dedicated_dod_forms::input(canvas, text, palette, scenario, x, y),
        "text-area" => dedicated_dod_forms::text_area(canvas, text, palette, scenario, x, y),
        "search-box" => dedicated_dod_forms::search(canvas, text, palette, scenario, x, y),
        "search-control-strip" => {
            dedicated_search_control_strip::search_control_strip(
                canvas, text, palette, scenario, x, y,
            );
        }
        _ => return false,
    }
    true
}

pub(super) fn forms(canvas: &mut Canvas, request: DedicatedPageRequest<'_>) -> bool {
    let DedicatedPageRequest {
        text,
        page,
        palette,
        scenario,
        x,
        y,
        ..
    } = request;
    match page {
        "form-field" => dedicated_dod_forms::form_field(canvas, text, palette, scenario, x, y),
        "selection-list" => {
            dedicated_dod_forms::selection_list(canvas, text, palette, scenario, x, y)
        }
        "checkbox" => dedicated_dod_forms::checkbox(canvas, text, palette, scenario, x, y),
        "radio" => dedicated_dod_forms::radio(canvas, text, palette, scenario, x, y),
        "tooltip" => dedicated_tooltip::tooltip(canvas, text, palette, scenario, x, y),
        "badge" => dedicated_dod_molecules::badge(canvas, text, palette, scenario, x, y),
        "chip" => dedicated_chip::chip(canvas, text, palette, scenario, x, y),
        "attachment-chip" => {
            dedicated_attachment_chip::attachment_chip(canvas, text, palette, scenario, x, y);
        }
        "chip-group" => {
            dedicated_chip_group::chip_group(canvas, text, palette, scenario, x, y);
        }
        "empty-state" => {
            dedicated_empty_state::empty_state(canvas, text, palette, scenario, x, y);
        }
        "key-cap" => dedicated_dod_molecules::key_cap(canvas, text, palette, scenario, x, y),
        "card" => dedicated_dod_molecules::card(canvas, text, palette, scenario, x, y),
        "diagnostics-list" => {
            dedicated_diagnostics_list::diagnostics_list(canvas, text, palette, scenario, x, y);
        }
        "list" => dedicated_list::list(canvas, text, palette, scenario, x, y),
        "settings-list" => {
            dedicated_settings_list::settings_list(canvas, text, palette, scenario, x, y);
        }
        _ => return false,
    }
    true
}

pub(super) fn components(canvas: &mut Canvas, request: DedicatedPageRequest<'_>) -> bool {
    let DedicatedPageRequest {
        text,
        page,
        node,
        palette,
        scenario,
        x,
        y,
        ..
    } = request;
    match page {
        "accordion" => dedicated_dod_molecules::accordion(canvas, text, palette, scenario, x, y),
        "tree-view" => {
            dedicated_dod_molecules::tree_view(
                canvas,
                text,
                node,
                palette,
                dedicated_dod_molecules::TreeViewRenderState {
                    scroll_offset_y: scenario.screen_state.tree_view_scroll_offset,
                    selected_id: scenario.screen_state.tree_view_selected_id,
                    focused_id: scenario.screen_state.tree_view_focused_id,
                    keyboard_committed: scenario.screen_state.last_action == "tree_keyboard_select",
                },
                x,
                y,
            );
        }
        "context-menu" => {
            dedicated_context_menu::context_menu(canvas, text, palette, scenario, x, y);
        }
        "split-pane" => dedicated_dod_molecules::split_pane(canvas, text, palette, scenario, x, y),
        "modal" | "modal-overlay" => {
            dedicated_modal::modal(canvas, text, palette, scenario, x, y);
        }
        "notification-toast" => {
            dedicated_notification_toast::notification_toast(canvas, text, palette, scenario, x, y);
        }
        _ => return false,
    }
    true
}
