use super::{
    Canvas, PhysicalCanvasBlitRequest, UiNode, UiTreeCanvasPalette, UiTreeCanvasRenderer,
    UiTreeRenderArea, can_render_partial_node_in_viewport, partial_canvas_phase,
    partial_node_inner_scroll_y, partial_node_temp_height,
};

pub(super) fn draw_partially_visible_node(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    node: &UiNode,
    x: usize,
    node_height: usize,
    source_y: f32,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
) {
    let temp = render_node_to_temp(
        renderer,
        canvas,
        node,
        x,
        node_height,
        source_y,
        area,
        palette,
    );
    blit_temp_node(canvas, node, source_y, area, &temp);
}

fn render_node_to_temp(
    renderer: &UiTreeCanvasRenderer,
    canvas: &Canvas,
    node: &UiNode,
    x: usize,
    node_height: usize,
    source_y: f32,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
) -> Canvas {
    let temp_height = partial_node_temp_height(node, node_height, area.height);
    let scale = canvas.scale_factor();
    let phase = partial_canvas_phase(canvas, area, source_y);
    /* WHY: 画素合わせで下端の罫線が移動しても、切り出し前の一時領域で欠けないようにする。 */
    let border_guard = usize::from(
        node.kind() == katana_ui_core::render_model::UiNodeKind::Grid
            && scale >= 2.0
            && scale.fract() == 0.0
            && (phase * f64::from(scale))
                .round()
                .rem_euclid(f64::from(scale))
                != 0.0,
    );
    let mut temp = Canvas::new_scaled_with_logical_phase(
        area.width,
        temp_height.saturating_add(border_guard),
        scale,
        canvas.logical_phase_x().saturating_add(area.x),
        phase,
        palette.background,
    );
    if node.kind() == katana_ui_core::render_model::UiNodeKind::Grid {
        /* WHY: 最終描画先の親clipを、一時Canvasの罫線描画座標へ写す。 */
        let source = temp.fractional_to_physical_y(source_y);
        let destination = canvas.to_physical_y(area.y);
        temp.grid_parent_clip_bottom = canvas.clip.map(|clip| {
            clip.bottom()
                .saturating_add(source)
                .saturating_sub(destination)
        });
    }
    let mut temp_y = 0;
    renderer.render_node(
        &mut temp,
        node,
        x.saturating_sub(area.x),
        &mut temp_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: area.width,
            height: temp_height,
            scroll_y: partial_node_inner_scroll_y(node, source_y),
        },
        palette,
    );
    temp
}

fn blit_temp_node(
    canvas: &mut Canvas,
    node: &UiNode,
    source_y: f32,
    area: UiTreeRenderArea,
    temp: &Canvas,
) {
    let source_y_physical = if can_render_partial_node_in_viewport(node) {
        0
    } else {
        temp.fractional_to_physical_y(source_y)
    };
    canvas.blit_canvas_physical(
        temp,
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
            source_y: source_y_physical,
            source_logical_y: if can_render_partial_node_in_viewport(node) {
                0.0
            } else {
                source_y
            },
        },
    );
}
