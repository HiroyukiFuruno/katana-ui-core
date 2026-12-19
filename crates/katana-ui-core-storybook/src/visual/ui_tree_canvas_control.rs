use super::canvas::Canvas;

use super::switch_control;

use super::text::TextRenderer;

use super::ui_tree_canvas_checkbox::UiTreeCheckboxRenderer;

use super::ui_tree_canvas_entry::UiTreeEntryRenderer;

use super::ui_tree_canvas_hit_metrics::{
    TEXT_HEIGHT, button_dimensions, dimension_px, toggle_dimensions,
};

use super::ui_tree_canvas_hover::UiTreeCanvasHover;

use super::ui_tree_canvas_loading::UiTreeLoadingRenderer;

use super::ui_tree_canvas_palette::UiTreeCanvasPalette;

use super::ui_tree_canvas_separator::UiTreeSeparatorRenderer;

use super::ui_tree_canvas_svg_icon::SvgIconRaster;

use super::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::render_model::{UiNode, UiVariant};

const TEXT_SIZE: f32 = 14.0;

const TOGGLE_LABEL_GAP: usize = 8;

const BUTTON_LABEL_X_PADDING: usize = 6;

const BUTTON_DEFAULT_ROW_GAP: usize = 8;

const TOGGLE_LABEL_Y_OFFSET: usize = 2;

const COMPACT_BUTTON_LABEL_Y_OFFSET: usize = 5;

const SURFACE_ICON_SIZE: usize = 20;

pub(super) struct UiTreeControlRenderer;

#[cfg(test)]
#[path = "ui_tree_canvas_control/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_control/draw.rs"]
mod draw;
use draw::surface_icon_role;

#[path = "ui_tree_canvas_control/draw_button_icon.rs"]
mod draw_button_icon;
