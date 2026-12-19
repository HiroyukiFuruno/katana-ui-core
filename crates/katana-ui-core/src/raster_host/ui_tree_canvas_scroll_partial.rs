use super::canvas::Canvas;

use super::ui_tree_canvas::UiTreeCanvasRenderer;

use super::ui_tree_canvas_hit_metrics::remaining_width;

use super::ui_tree_canvas_palette::UiTreeCanvasPalette;

use super::ui_tree_canvas_scroll_measure::can_render_partial_media_frame_stack;

use super::ui_tree_canvas_types::{PhysicalCanvasBlitRequest, UiTreeRenderArea};

use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiVisualRole};

#[path = "ui_tree_canvas_scroll_partial_generic.rs"]
mod generic;

const HOVER_SURFACE_PARTIAL_CLIP_GUARD: usize = 20;

const HOVER_SURFACE_ALPHA: u8 = 96;

fn draw_partially_visible_media_frame_stack(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    node: &UiNode,
    x: usize,
    node_height: usize,
    source_y: f32,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
) {
    let temp_height = node_height.max(1);
    let mut temp = Canvas::new_scaled_with_logical_phase(
        area.width,
        temp_height,
        canvas.scale_factor(),
        canvas.logical_phase_x().saturating_add(area.x),
        partial_canvas_phase(canvas, area, source_y),
        palette.background,
    );
    let local_x = x.saturating_sub(area.x);
    let mut draw_y = 0;
    renderer.render_node(
        &mut temp,
        node,
        local_x,
        &mut draw_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: area.width,
            height: temp_height,
            scroll_y: 0.0,
        },
        palette,
    );
    canvas.blit_canvas_physical(
        &temp,
        PhysicalCanvasBlitRequest {
            dest_x: canvas.to_physical_x(area.x),
            dest_y: canvas.to_physical_y(area.y),
            dest_logical_x: area.x,
            dest_logical_y: area.y,
            width: canvas
                .unclipped_physical_x(area.x.saturating_add(area.width))
                .saturating_sub(canvas.unclipped_physical_x(area.x)),
            height: canvas
                .unclipped_physical_y(area.y.saturating_add(area.height))
                .saturating_sub(canvas.unclipped_physical_y(area.y)),
            source_y: temp.fractional_to_physical_y(source_y),
            source_logical_y: source_y,
        },
    );
}

#[cfg(test)]
fn physical_scroll_offset(logical_offset: f32, scale_factor: f32) -> usize {
    (f64::from(logical_offset.max(0.0)) * f64::from(scale_factor)).round() as usize
}

#[cfg(test)]
fn physical_scroll_extent(logical_start: f32, logical_length: f32, scale_factor: f32) -> usize {
    physical_scroll_offset(logical_start + logical_length, scale_factor)
        .saturating_sub(physical_scroll_offset(logical_start, scale_factor))
}

fn partial_canvas_phase(canvas: &Canvas, area: UiTreeRenderArea, source_y: f32) -> f64 {
    canvas.effective_logical_phase_y() + area.y as f64 - f64::from(source_y)
}

fn partial_node_inner_scroll_y(node: &UiNode, source_y: f32) -> f32 {
    if can_render_partial_node_in_viewport(node) {
        return source_y;
    }
    0.0
}

#[cfg(test)]
#[path = "ui_tree_canvas_scroll_partial/ui_tree_canvas_scroll_partial_tests.rs"]
mod tests;

#[path = "ui_tree_canvas_scroll_partial/node_draw_partially.rs"]
mod node_draw_partially;
pub(super) use node_draw_partially::draw_partially_visible_node;
use node_draw_partially::{can_render_partial_node_in_viewport, partial_node_temp_height};
#[cfg(test)]
use node_draw_partially::{draw_partially_visible_hover_text_surface, hover_surface_width};
