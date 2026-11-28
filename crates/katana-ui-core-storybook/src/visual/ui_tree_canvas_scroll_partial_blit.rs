use super::super::canvas::Canvas;
use super::super::ui_tree_canvas_types::{PhysicalCanvasBlitRequest, UiTreeRenderArea};

pub(super) fn blit_partial_canvas(
    canvas: &mut Canvas,
    temp: &Canvas,
    area: UiTreeRenderArea,
    source_y: f32,
    source_is_viewport: bool,
    physical_source_y: usize,
) {
    canvas.blit_canvas_physical(
        temp,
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
            source_y: physical_source_y,
            source_logical_y: if source_is_viewport { 0.0 } else { source_y },
        },
    );
}
