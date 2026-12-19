use super::{
    Canvas, INDENT, NODE_GAP, UiNode, UiNodeKind, UiTreeCanvasPalette, UiTreeCanvasRenderer,
    UiTreeRenderArea, UiTreeTextMetrics, dimension_px, draw_hover_background, has_absolute_child,
    is_outside_vertical_viewport, remaining_width,
};

use crate::raster_host::text::RichTextStyle;

use crate::raster_host::ui_tree_canvas_text::UiTreeTextRenderer;

#[cfg(test)]
#[path = "ui_tree_canvas_renderer_cursor/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_renderer_cursor/cursor_logical_draw.rs"]
mod cursor_logical_draw;

#[path = "ui_tree_canvas_renderer_cursor/accordion_draw_label.rs"]
mod accordion_draw_label;
use accordion_draw_label::logical_canvas_boundary;
