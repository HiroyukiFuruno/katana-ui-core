use super::{
    Canvas, DedicatedPageRequest, dedicated_banner, dedicated_breadcrumb,
    dedicated_closeable_tab_strip, dedicated_collapsible_panel, dedicated_command_palette,
    dedicated_dod_forms, dedicated_dod_layout_align_center, dedicated_dod_layout_column,
    dedicated_dod_layout_grid, dedicated_dod_layout_scroll_area, dedicated_dod_layout_stack,
    dedicated_dod_layouts, dedicated_dod_molecule_menu, dedicated_dod_molecules,
    dedicated_dod_runtime_motion, dedicated_drag_and_drop, dedicated_dynamic_array_editor,
    dedicated_hover_card, dedicated_menu_button, dedicated_shortcut_cheatsheet,
    dedicated_shortcut_combo, dedicated_side_menu, dedicated_skeleton_cluster,
    dedicated_startup_state_panel, dedicated_status_bar, dedicated_tabs,
    dedicated_toast_stack_manager, dedicated_toolbar, dedicated_virtualization,
    dedicated_window_control_button_group,
};

pub(super) fn tree(canvas: &mut Canvas, request: DedicatedPageRequest<'_>) -> bool {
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
        "banner" => dedicated_banner::banner(canvas, text, palette, scenario, x, y),
        "toast-stack-manager" => {
            dedicated_toast_stack_manager::toast_stack_manager(
                canvas, text, palette, scenario, x, y,
            );
        }
        "popover" => dedicated_dod_forms::popover(canvas, text, palette, scenario, x, y),
        "hover-card" => dedicated_hover_card::hover_card(canvas, text, palette, scenario, x, y),
        "tabs" => dedicated_tabs::tabs(canvas, text, palette, scenario, x, y),
        "toolbar" => dedicated_toolbar::toolbar(canvas, text, palette, scenario, x, y),
        "breadcrumb" => dedicated_breadcrumb::breadcrumb(canvas, text, palette, scenario, x, y),
        "status-bar" => {
            dedicated_status_bar::status_bar(canvas, text, palette, scenario, x, y);
        }
        "shortcut-combo" => {
            dedicated_shortcut_combo::shortcut_combo(canvas, text, palette, scenario, x, y);
        }
        "shortcut-cheatsheet" => {
            dedicated_shortcut_cheatsheet::shortcut_cheatsheet(
                canvas, text, palette, scenario, x, y,
            );
        }
        "closeable-tab-strip" => {
            dedicated_closeable_tab_strip::closeable_tab_strip(
                canvas, text, palette, scenario, x, y,
            );
        }
        _ => return false,
    }
    true
}

pub(super) fn overlays(canvas: &mut Canvas, request: DedicatedPageRequest<'_>) -> bool {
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
        "collapsible-panel" => {
            dedicated_collapsible_panel::collapsible_panel(canvas, text, palette, scenario, x, y);
        }
        "color-picker-rgba" => {
            dedicated_dod_molecules::color_picker(canvas, text, palette, scenario, x, y);
        }
        "code-diff" => dedicated_dod_molecules::code_diff(canvas, text, palette, scenario, x, y),
        "dynamic-array-editor" => {
            dedicated_dynamic_array_editor::dynamic_array_editor(
                canvas, text, palette, scenario, x, y,
            );
        }
        "motion" => dedicated_dod_runtime_motion::motion(canvas, text, palette, scenario, x, y),
        "virtualization" => {
            dedicated_virtualization::virtualization(canvas, text, palette, scenario, x, y);
        }
        "drag-and-drop" => {
            dedicated_drag_and_drop::drag_and_drop(canvas, text, palette, scenario, x, y);
        }
        "skeleton-cluster" => {
            dedicated_skeleton_cluster::skeleton_cluster(canvas, text, palette, scenario, x, y);
        }
        "window-control-button-group" => {
            dedicated_window_control_button_group::window_control_button_group(
                canvas, text, palette, scenario, x, y,
            );
        }
        _ => return false,
    }
    true
}

pub(super) fn navigation(canvas: &mut Canvas, request: DedicatedPageRequest<'_>) -> bool {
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
        "startup-state-panel" => {
            dedicated_startup_state_panel::startup_state_panel(
                canvas, text, palette, scenario, x, y,
            );
        }
        "menu" => dedicated_dod_molecule_menu::menu(canvas, text, palette, scenario, x, y),
        "command-palette" => {
            dedicated_command_palette::command_palette(canvas, text, palette, scenario, x, y);
        }
        "menu-button" => {
            dedicated_menu_button::menu_button(canvas, text, palette, scenario, x, y);
        }
        "side-menu" => dedicated_side_menu::side_menu(canvas, text, palette, scenario, x, y),
        "row" => dedicated_dod_layouts::row(canvas, text, palette, scenario, x, y),
        "column" => dedicated_dod_layout_column::column(canvas, text, palette, scenario, x, y),
        "stack" => dedicated_dod_layout_stack::stack(canvas, text, palette, scenario, x, y),
        "grid" => dedicated_dod_layout_grid::grid(canvas, text, palette, scenario, x, y),
        "align-center" => {
            dedicated_dod_layout_align_center::align_center(canvas, text, palette, scenario, x, y);
        }
        "scroll-area" => {
            dedicated_dod_layout_scroll_area::scroll_area(canvas, text, palette, scenario, x, y);
        }
        _ => return false,
    }
    true
}
