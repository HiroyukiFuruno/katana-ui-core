use super::canvas::Canvas;

use super::ui_tree_canvas::UiTreeCanvasRenderer;

use super::ui_tree_canvas_palette::UiTreeCanvasPalette;

use super::ui_tree_canvas_scroll_measure::can_render_partial_media_frame_stack;

use super::ui_tree_canvas_types::{PhysicalCanvasBlitRequest, UiTreeRenderArea};

use katana_ui_core::render_model::{UiNode, UiNodeKind};

const HOVER_SURFACE_ALPHA: u8 = 96;

#[path = "ui_tree_canvas_scroll_partial_blit.rs"]
mod blit;

#[path = "ui_tree_canvas_scroll_partial_plan.rs"]
mod plan;

use blit::blit_partial_canvas;

use plan::{
    can_render_partial_hover_text_surface, can_render_partial_node_in_viewport,
    hover_surface_width, partial_node_inner_scroll_y, partial_node_temp_height,
};

#[derive(Clone, Copy)]
struct PartialNodeDrawRequest<'a> {
    node: &'a UiNode,
    x: usize,
    node_height: usize,
    source_y: f32,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
}

fn draw_partially_visible_hover_text_surface(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    node: &UiNode,
    x: usize,
    source_y: f32,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
    node_height: usize,
) {
    let Some(child) = node.children().first() else {
        return;
    };
    let visible_height = (node_height as f32 - source_y)
        .max(0.0)
        .min(area.height as f32);
    if visible_height <= 0.0 {
        return;
    }
    draw_partially_visible_node(
        renderer,
        canvas,
        child,
        x,
        node_height,
        source_y,
        area,
        palette,
    );
    canvas.blend_rect_at_logical_y(
        x,
        area.y as f32,
        hover_surface_width(node, x, area),
        visible_height,
        palette.hover_background,
        HOVER_SURFACE_ALPHA,
    );
}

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
                .to_physical_x(area.x.saturating_add(area.width))
                .saturating_sub(canvas.to_physical_x(area.x)),
            height: canvas
                .to_physical_y(area.y.saturating_add(area.height))
                .saturating_sub(canvas.to_physical_y(area.y)),
            source_y: temp.fractional_to_physical_y(source_y),
            source_logical_y: source_y,
        },
    );
}

#[cfg(test)]
#[path = "ui_tree_canvas_scroll_partial/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_scroll_partial/draw_partially_visible.rs"]
mod draw_partially_visible;
pub(super) use draw_partially_visible::draw_partially_visible_node;
use draw_partially_visible::partial_canvas_phase;
