use super::canvas::Canvas;

use super::text::TextRenderer;

use super::ui_tree_canvas_palette::UiTreeCanvasPalette;

use katana_ui_core::render_model::{
    UiContextMenuAnchor, UiContextMenuItem, UiContextMenuItemKind, UiHostActionPlan, UiNode,
    UiNodeKind,
};

const ITEM_HEIGHT: usize = 24;

const TEXT_SIZE: f32 = 14.0;

const CHECK_SIZE: usize = 8;

const CHECK_X: usize = 8;

const LABEL_X: usize = 24;

const LABEL_Y: usize = 5;

const DIVIDER_X_INSET: usize = 8;

const DIVIDER_WIDTH_INSET: usize = 16;

const DIVIDER_HEIGHT: usize = 1;

const CHECK_Y_OFFSET: usize = 8;

const SHORTCUT_COLUMN_WIDTH: usize = 64;

pub(super) struct UiTreeContextMenuRenderer;

#[derive(Clone, Copy)]
struct ContextMenuRect {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

#[cfg(test)]
#[path = "ui_tree_canvas_context_menu/ui_tree_canvas_context_menu_tests.rs"]
mod tests;

#[path = "ui_tree_canvas_context_menu/context_menu.rs"]
mod context_menu;
use context_menu::find_context_menu;

#[path = "ui_tree_canvas_context_menu/draw_item_at.rs"]
mod draw_item_at;
