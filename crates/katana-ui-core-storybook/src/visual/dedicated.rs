use super::canvas::Canvas;
use super::dedicated_attachment_chip;
use super::dedicated_banner;
use super::dedicated_breadcrumb;
use super::dedicated_chip;
use super::dedicated_chip_group;
use super::dedicated_closeable_tab_strip;
use super::dedicated_collapsible_panel;
use super::dedicated_command_palette;
use super::dedicated_context_menu;
use super::dedicated_diagnostics_list;
use super::dedicated_dod_atom_divider;
use super::dedicated_dod_atom_spacer;
use super::dedicated_dod_atoms;
use super::dedicated_dod_forms;
use super::dedicated_dod_layout_align_center;
use super::dedicated_dod_layout_column;
use super::dedicated_dod_layout_grid;
use super::dedicated_dod_layout_scroll_area;
use super::dedicated_dod_layout_stack;
use super::dedicated_dod_layouts;
use super::dedicated_dod_molecule_menu;
use super::dedicated_dod_molecules;
use super::dedicated_dod_runtime_motion;
use super::dedicated_drag_and_drop;
use super::dedicated_dynamic_array_editor;
use super::dedicated_empty_state;
use super::dedicated_fallback;
use super::dedicated_foundation_panel;
use super::dedicated_hover_card;
use super::dedicated_list;
use super::dedicated_menu_button;
use super::dedicated_modal;
use super::dedicated_notification_toast;
use super::dedicated_search_control_strip;
use super::dedicated_settings_list;
use super::dedicated_shortcut_cheatsheet;
use super::dedicated_shortcut_combo;
use super::dedicated_side_menu;
use super::dedicated_skeleton_cluster;
use super::dedicated_startup_state_panel;
use super::dedicated_status_bar;
use super::dedicated_tabs;
use super::dedicated_toast_stack_manager;
use super::dedicated_toolbar;
use super::dedicated_tooltip;
use super::dedicated_virtualization;
use super::dedicated_window_control_button_group;
use super::palette::VisualPalette;
use super::render_context::ScenarioContext;
use super::text::TextRenderer;
use katana_ui_core::render_model::UiNode;

#[derive(Clone, Copy)]
pub(super) struct DedicatedPageRequest<'a> {
    pub(super) text: &'a TextRenderer,
    pub(super) page: &'a str,
    pub(super) node: &'a UiNode,
    pub(super) palette: &'a VisualPalette,
    pub(super) scenario: ScenarioContext<'a>,
    pub(super) x: usize,
    pub(super) y: usize,
}

#[path = "dedicated_dispatch_primary.rs"]
mod dedicated_dispatch_primary;
#[path = "dedicated_dispatch_secondary.rs"]
mod dedicated_dispatch_secondary;

pub(super) fn draw_page(canvas: &mut Canvas, request: DedicatedPageRequest<'_>) {
    if dedicated_dispatch_primary::foundation(canvas, request)
        || dedicated_dispatch_primary::buttons(canvas, request)
        || dedicated_dispatch_primary::forms(canvas, request)
        || dedicated_dispatch_primary::components(canvas, request)
        || dedicated_dispatch_secondary::tree(canvas, request)
        || dedicated_dispatch_secondary::overlays(canvas, request)
        || dedicated_dispatch_secondary::navigation(canvas, request)
    {
        return;
    }
    dedicated_fallback::draw(
        canvas,
        request.text,
        request.node,
        request.palette,
        request.x,
        request.y,
    );
}
