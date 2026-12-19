use super::canvas::Canvas;

use super::dedicated_context_menu_labels as labels;

use super::dedicated_context_menu_metrics as cm;

use super::dedicated_context_menu_submenu;

use super::dedicated_dod_common::{self as common, Rect};

use super::dedicated_dod_metrics as m;

use super::layout_metrics::LayoutRect;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

pub(super) use dedicated_context_menu_submenu::ContextMenuPreviewCommand;

#[derive(Clone, Copy)]
struct MenuRowSpec<'a> {
    index: usize,
    label: &'a str,
    shortcut: &'a str,
    active: bool,
    destructive: bool,
}

pub(super) fn command_at(
    component_x: usize,
    component_y: usize,
    x: usize,
    y: usize,
    submenu_open: bool,
) -> Option<ContextMenuPreviewCommand> {
    dedicated_context_menu_submenu::command_at(component_x, component_y, x, y, submenu_open)
}

impl<'a> MenuRowSpec<'a> {
    const fn new(
        index: usize,
        label: &'a str,
        shortcut: &'a str,
        active: bool,
        destructive: bool,
    ) -> Self {
        Self {
            index,
            label,
            shortcut,
            active,
            destructive,
        }
    }

    const fn edit() -> Self {
        Self::new(cm::ROW_EDIT, "編集", "", false, false)
    }

    const fn copy() -> Self {
        Self::new(cm::ROW_COPY, "Copy", "Cmd+C", true, false)
    }

    const fn insert() -> Self {
        Self::new(cm::ROW_INSERT, "Insert", ">", false, false)
    }

    fn preset(preset_index: usize) -> Self {
        Self::new(
            cm::ROW_PRESET,
            labels::preset_row_label(preset_index),
            labels::preset_shortcut(preset_index),
            false,
            preset_index == cm::PRESET_ICON_SHORTCUT,
        )
    }
}

pub(super) fn insert_row_rect(component_x: usize, component_y: usize) -> LayoutRect {
    dedicated_context_menu_submenu::insert_row_rect(component_x, component_y)
}

#[cfg(test)]
pub(super) fn submenu_link_rect(component_x: usize, component_y: usize) -> LayoutRect {
    dedicated_context_menu_submenu::submenu_link_rect(component_x, component_y)
}

#[path = "dedicated_context_menu_popup/draw_row.rs"]
mod draw_row;
pub(super) use draw_row::draw_menu;
