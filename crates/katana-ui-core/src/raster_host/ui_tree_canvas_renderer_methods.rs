use super::{
    Canvas, ContainerPadding, INDENT, NODE_GAP, TEXT_HEIGHT, UiNode, UiNodeKind,
    UiTreeCanvasPalette, UiTreeCanvasRenderer, UiTreeRenderArea, UiTreeSettingsContext,
    UiVisualRole, absolute_child_rect, child_container_x, child_render_area, dimension_px,
    draw_hover_surface, draw_label, gap_after_child, has_absolute_child, is_absolute,
    is_outside_vertical_viewport, remaining_width, should_draw_container_label, stack_frame_height,
};

use crate::raster_host::ui_tree_canvas_scroll_measure::measured_node_height;

use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

#[cfg(test)]
#[path = "ui_tree_canvas_scrolled_overlay_tests.rs"]
mod scrolled_overlay_tests;

#[cfg(test)]
#[path = "ui_tree_canvas_renderer_methods/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_renderer_methods/draw.rs"]
mod draw;

#[path = "ui_tree_canvas_renderer_methods/draw_container.rs"]
mod draw_container;
pub(in crate::raster_host) use draw_container::hover_surface_child_clip_height;
