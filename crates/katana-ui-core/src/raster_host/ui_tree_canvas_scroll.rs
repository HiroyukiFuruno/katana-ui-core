use super::canvas::Canvas;

use super::ui_tree_canvas::UiTreeCanvasRenderer;

use super::ui_tree_canvas_hit_metrics::child_container_x;

use super::ui_tree_canvas_hit_metrics::dimension_px;

use super::ui_tree_canvas_palette::UiTreeCanvasPalette;

use super::ui_tree_canvas_scroll_measure::{
    ContainerPadding, can_render_children_incrementally, child_render_area, container_gap,
};

use super::ui_tree_canvas_scroll_partial::draw_partially_visible_node;

#[path = "ui_tree_canvas_scroll_leaf.rs"]
mod leaf;

use super::ui_tree_canvas_text::{UiTreeTextContext, UiTreeTextRenderer};

use super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

use super::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::render_model::{UiNode, UiNodeKind, UiScrollAreaProps, UiVisualRole};

struct ScrollDrawContext<'renderer, 'canvas> {
    renderer: &'renderer UiTreeCanvasRenderer,
    canvas: &'canvas mut Canvas,
    source_y: f32,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
    text_context: UiTreeTextContext<'renderer>,
}

#[cfg(test)]
#[path = "ui_tree_canvas_scroll_hover_surface_fractional_tests.rs"]
mod hover_surface_fractional_tests;

#[cfg(test)]
#[path = "ui_tree_canvas_scroll_hover_surface_tests.rs"]
mod hover_surface_tests;

#[cfg(test)]
#[path = "ui_tree_canvas_scroll/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_scroll/children_draw_text.rs"]
mod children_draw_text;
pub(in crate::raster_host) use children_draw_text::auto_hover_text_child;
use children_draw_text::{
    draw_clipped_incremental_children, draw_visible_children, logical_text_height,
};

#[path = "ui_tree_canvas_scroll/draw_scroll_node.rs"]
mod draw_scroll_node;
pub(super) use draw_scroll_node::draw_scroll_area;
use draw_scroll_node::{draw_visible_node, logical_node_height, partial_scroll_source_offset};
