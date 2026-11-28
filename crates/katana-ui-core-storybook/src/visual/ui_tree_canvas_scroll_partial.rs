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
    let request = PartialNodeDrawRequest {
        node,
        x,
        node_height,
        source_y: source_y.max(0.0),
        area,
        palette,
    };
    if request.source_y >= request.node_height as f32 {
        return;
    }
    if draw_partially_visible_special_node(renderer, canvas, request) {
        return;
    }
    draw_partially_visible_canvas(renderer, canvas, request);
}

fn draw_partially_visible_special_node(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    request: PartialNodeDrawRequest<'_>,
) -> bool {
    if request.node.kind() == UiNodeKind::ImageSurface {
        draw_partially_visible_image_node(
            renderer,
            canvas,
            request.node,
            request.x,
            request.source_y,
            request.area,
            request.palette,
        );
        return true;
    }
    if can_render_partial_hover_text_surface(request.node) {
        draw_partially_visible_hover_text_surface(
            renderer,
            canvas,
            request.node,
            request.x,
            request.source_y,
            request.area,
            request.palette,
            request.node_height,
        );
        return true;
    }
    if can_render_partial_media_frame_stack(request.node) {
        draw_partially_visible_media_frame_stack(
            renderer,
            canvas,
            request.node,
            request.x,
            request.node_height,
            request.source_y,
            request.area,
            request.palette,
        );
        return true;
    }
    false
}

fn draw_partially_visible_canvas(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    request: PartialNodeDrawRequest<'_>,
) {
    let temp_height =
        partial_node_temp_height(request.node, request.node_height, request.area.height);
    let mut temp = Canvas::new_scaled_with_logical_phase(
        request.area.width,
        temp_height,
        canvas.scale_factor(),
        canvas.logical_phase_x().saturating_add(request.area.x),
        partial_canvas_phase(canvas, request.area, request.source_y),
        request.palette.background,
    );
    let mut temp_y = 0;
    let local_x = request.x.saturating_sub(request.area.x);
    renderer.render_node(
        &mut temp,
        request.node,
        local_x,
        &mut temp_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: request.area.width,
            height: temp_height,
            scroll_y: partial_node_inner_scroll_y(request.node, request.source_y),
        },
        request.palette,
    );
    let blit_source_y = if can_render_partial_node_in_viewport(request.node) {
        0
    } else {
        temp.fractional_to_physical_y(request.source_y)
    };
    blit_partial_canvas(
        canvas,
        &temp,
        request.area,
        request.source_y,
        can_render_partial_node_in_viewport(request.node),
        blit_source_y,
    );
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

fn draw_partially_visible_image_node(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    node: &UiNode,
    x: usize,
    source_y: f32,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
) {
    let mut draw_y = area.y;
    renderer.render_node(
        canvas,
        node,
        x,
        &mut draw_y,
        UiTreeRenderArea {
            x: area.x,
            y: area.y,
            width: area.width,
            height: area.height,
            scroll_y: source_y,
        },
        palette,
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

fn partial_canvas_phase(canvas: &Canvas, area: UiTreeRenderArea, source_y: f32) -> f64 {
    canvas.effective_logical_phase_y() + area.y as f64 - f64::from(source_y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use katana_ui_core::atom::Text;
    use katana_ui_core::render_model::{UiDimension, UiPosition, UiScrollAreaProps, UiVisualRole};
    use katana_ui_core::theme::ThemeSnapshot;

    fn render_context() -> (UiTreeCanvasRenderer, UiTreeCanvasPalette, UiTreeRenderArea) {
        let theme = ThemeSnapshot::dark();
        (
            UiTreeCanvasRenderer::new(theme.clone()),
            UiTreeCanvasPalette::from_theme(&theme),
            UiTreeRenderArea {
                x: 4,
                y: 3,
                width: 80,
                height: 40,
                scroll_y: 0.0,
            },
        )
    }

    #[test]
    fn partial_renderer_covers_noop_image_hover_and_generic_nodes() {
        let (renderer, palette, area) = render_context();
        let mut canvas = Canvas::new(96, 48, palette.background);
        let text: UiNode = Text::new("partial text").into();
        assert_out_of_range_partial_text_is_not_drawn(&renderer, &mut canvas, &text, area, palette);
        draw_partial_image_and_hover(&renderer, &mut canvas, area, palette);
        draw_partial_generic_and_empty_hover(&renderer, &mut canvas, &text, area, palette);
    }

    fn assert_out_of_range_partial_text_is_not_drawn(
        renderer: &UiTreeCanvasRenderer,
        canvas: &mut Canvas,
        text: &UiNode,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        draw_partially_visible_node(renderer, canvas, text, 8, 20, 20.0, area, palette);
        assert!(
            canvas
                .pixels()
                .iter()
                .all(|pixel| *pixel == palette.background)
        );
    }

    fn draw_partial_image_and_hover(
        renderer: &UiTreeCanvasRenderer,
        canvas: &mut Canvas,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let image = UiNode::new(UiNodeKind::ImageSurface, "");
        draw_partially_visible_node(renderer, canvas, &image, 8, 20, 1.0, area, palette);

        let hover = UiNode::new(UiNodeKind::Stack, "")
            .visual_role(UiVisualRole::HoverSurface)
            .width(UiDimension::Px(30))
            .child(Text::new("hover"));
        draw_partially_visible_node(renderer, canvas, &hover, 8, 24, 4.0, area, palette);
        assert!(
            canvas
                .pixels()
                .iter()
                .any(|pixel| *pixel != palette.background)
        );
    }

    fn draw_partial_generic_and_empty_hover(
        renderer: &UiTreeCanvasRenderer,
        canvas: &mut Canvas,
        text: &UiNode,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let generic_hover = UiNode::new(UiNodeKind::Stack, "")
            .visual_role(UiVisualRole::HoverSurface)
            .child(UiNode::new(UiNodeKind::Divider, ""));
        draw_partially_visible_node(renderer, canvas, &generic_hover, 8, 24, 4.0, area, palette);
        draw_partially_visible_node(renderer, canvas, text, 8, 24, 4.0, area, palette);

        let empty_hover =
            UiNode::new(UiNodeKind::Stack, "").visual_role(UiVisualRole::HoverSurface);
        let hover = UiNode::new(UiNodeKind::Stack, "")
            .visual_role(UiVisualRole::HoverSurface)
            .width(UiDimension::Px(30))
            .child(Text::new("hover"));
        draw_partially_visible_hover_text_surface(
            renderer,
            canvas,
            &empty_hover,
            8,
            0.0,
            area,
            palette,
            0,
        );
        draw_partially_visible_hover_text_surface(
            renderer, canvas, &hover, 8, 0.0, area, palette, 0,
        );
    }

    #[test]
    fn partial_renderer_covers_absolute_media_frame_and_helpers() {
        let (renderer, palette, area) = render_context();
        let mut canvas = Canvas::new(96, 48, palette.background);
        let overlay = UiNode::new(UiNodeKind::Button, "overlay")
            .position(UiPosition::Absolute)
            .width(UiDimension::Px(10))
            .height(UiDimension::Px(10));
        let media_frame = UiNode::new(UiNodeKind::Stack, "")
            .visual_role(UiVisualRole::MediaFrame)
            .child(Text::new("body"))
            .child(overlay);

        assert!(can_render_partial_node_in_viewport(&media_frame));
        draw_partially_visible_node(
            &renderer,
            &mut canvas,
            &media_frame,
            8,
            30,
            5.0,
            area,
            palette,
        );
        assert!(
            canvas
                .pixels()
                .iter()
                .any(|pixel| *pixel != palette.background)
        );

        assert_eq!(partial_node_temp_height(&media_frame, 30, 40), 40);
        assert_eq!(partial_node_inner_scroll_y(&media_frame, 7.0), 7.0);
        let plain = UiNode::new(UiNodeKind::Column, "");
        assert_eq!(partial_node_temp_height(&plain, 30, 40), 30);
        assert_eq!(partial_node_inner_scroll_y(&plain, 7.0), 0.0);
        let hover = UiNode::new(UiNodeKind::Stack, "").visual_role(UiVisualRole::HoverSurface);
        assert_eq!(partial_node_temp_height(&hover, 30, 40), 50);
        assert_eq!(hover_surface_width(&hover, 10, area), 74);
        let fixed = hover.width(UiDimension::Px(32));
        assert_eq!(hover_surface_width(&fixed, 10, area), 32);
    }

    #[test]
    fn fractional_scale_partial_text_matches_the_full_physical_crop_at_nonzero_phase() {
        let (renderer, palette, area) = render_context();
        let text: UiNode = Text::new("phase-aware partial text").into();
        let source_y = 0.75;
        let mut full = Canvas::new_scaled_with_logical_phase(
            area.width,
            area.height,
            1.25,
            area.x,
            area.y as f64 - f64::from(source_y),
            palette.background,
        );
        let mut full_y = 0;
        renderer.render_node(
            &mut full,
            &text,
            4,
            &mut full_y,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: area.width,
                height: area.height,
                scroll_y: source_y,
            },
            palette,
        );
        let mut partial = Canvas::new_scaled(96, 48, 1.25, palette.background);
        draw_partially_visible_node(
            &renderer,
            &mut partial,
            &text,
            8,
            30,
            source_y,
            area,
            palette,
        );

        let physical_dest_x = partial.to_physical_x(area.x);
        let physical_dest_y = partial.to_physical_y(area.y);
        for y in 0..full.height() {
            for x in 0..full.width() {
                assert_eq!(
                    full.pixels()[y * full.width() + x],
                    partial.pixels()[(physical_dest_y + y) * partial.width() + physical_dest_x + x],
                    "partial text differs from the full physical crop at x={x}, y={y}"
                );
            }
        }
    }

    #[test]
    fn nested_scroll_partial_matches_full_crop_with_destination_logical_phase() {
        let (renderer, palette, area) = render_context();
        let source_y = 0.75;
        let target_phase_x = 3_usize;
        let target_phase_y = 2.5;
        let outer = nested_scroll_node(area);
        let source = render_nested_scroll_source(
            &renderer,
            &outer,
            area,
            palette,
            source_y,
            target_phase_x,
            target_phase_y,
        );
        let expected = render_expected_nested_crop(
            &source,
            area,
            palette,
            source_y,
            target_phase_x,
            target_phase_y,
        );
        let partial = render_nested_partial_crop(
            &renderer,
            &outer,
            area,
            palette,
            source_y,
            target_phase_x,
            target_phase_y,
        );
        assert_nested_partial_matches_expected(&expected, &partial);
        assert_nested_text_run_bounds(&expected, &partial);
        assert_nested_text_selection_metadata(&expected, &partial);
    }

    fn nested_scroll_node(area: UiTreeRenderArea) -> UiNode {
        let inner = UiNode::new(UiNodeKind::ScrollArea, "")
            .scroll_area(UiScrollAreaProps {
                viewport_width: area.width as u32,
                viewport_height: area.height as u32,
                offset_y: 1,
                ..UiScrollAreaProps::default()
            })
            .child(Text::new("nested phase-aware scroll content"));
        UiNode::new(UiNodeKind::ScrollArea, "")
            .scroll_area(UiScrollAreaProps {
                viewport_width: area.width as u32,
                viewport_height: area.height as u32,
                ..UiScrollAreaProps::default()
            })
            .child(inner)
    }

    fn render_nested_scroll_source(
        renderer: &UiTreeCanvasRenderer,
        outer: &UiNode,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
        source_y: f32,
        target_phase_x: usize,
        target_phase_y: f64,
    ) -> Canvas {
        let mut source = Canvas::new_scaled_with_logical_phase(
            area.width,
            30,
            1.25,
            target_phase_x.saturating_add(area.x),
            target_phase_y + area.y as f64 - f64::from(source_y),
            palette.background,
        );
        let mut source_y_cursor = 0;
        renderer.render_node(
            &mut source,
            outer,
            4,
            &mut source_y_cursor,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: area.width,
                height: 30,
                scroll_y: 0.0,
            },
            palette,
        );
        source
    }

    fn render_expected_nested_crop(
        source: &Canvas,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
        source_y: f32,
        target_phase_x: usize,
        target_phase_y: f64,
    ) -> Canvas {
        let mut expected = Canvas::new_scaled_with_logical_phase(
            96,
            48,
            1.25,
            target_phase_x,
            target_phase_y,
            palette.background,
        );
        let dest_x = expected.to_physical_x(area.x);
        let dest_y = expected.to_physical_y(area.y);
        expected.blit_canvas_physical(
            source,
            PhysicalCanvasBlitRequest {
                dest_x,
                dest_y,
                dest_logical_x: area.x,
                dest_logical_y: area.y,
                width: expected.to_physical_x(area.x.saturating_add(area.width)) - dest_x,
                height: expected.to_physical_y(area.y.saturating_add(area.height)) - dest_y,
                source_y: source.fractional_to_physical_y(source_y),
                source_logical_y: source_y,
            },
        );
        expected
    }

    fn render_nested_partial_crop(
        renderer: &UiTreeCanvasRenderer,
        outer: &UiNode,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
        source_y: f32,
        target_phase_x: usize,
        target_phase_y: f64,
    ) -> Canvas {
        let mut partial = Canvas::new_scaled_with_logical_phase(
            96,
            48,
            1.25,
            target_phase_x,
            target_phase_y,
            palette.background,
        );
        draw_partially_visible_node(
            renderer,
            &mut partial,
            outer,
            8,
            30,
            source_y,
            area,
            palette,
        );
        partial
    }

    fn assert_nested_partial_matches_expected(expected: &Canvas, partial: &Canvas) {
        assert_eq!(
            expected.pixels(),
            partial.pixels(),
            "nested partial scroll must use the destination canvas logical phase"
        );
        assert_eq!(
            expected.text_runs(),
            partial.text_runs(),
            "nested partial scroll must preserve the full crop's selectable text bounds"
        );
    }

    fn assert_nested_text_run_bounds(expected: &Canvas, partial: &Canvas) {
        let expected_run = nested_text_run(expected, "full crop");
        let partial_run = nested_text_run(partial, "partial crop");
        assert_eq!(
            (
                expected_run.x(),
                expected_run.y(),
                expected_run.width(),
                expected_run.height()
            ),
            (
                partial_run.x(),
                partial_run.y(),
                partial_run.width(),
                partial_run.height()
            ),
            "nested partial scroll must retain the logical text-run hit bounds"
        );
    }

    fn assert_nested_text_selection_metadata(expected: &Canvas, partial: &Canvas) {
        let expected_run = nested_text_run(expected, "full crop");
        let partial_run = nested_text_run(partial, "partial crop");
        assert_eq!(
            expected.copy_text_in_selection(
                Some((expected_run.x(), expected_run.y())),
                Some((expected_run.right(), expected_run.bottom())),
            ),
            partial.copy_text_in_selection(
                Some((partial_run.x(), partial_run.y())),
                Some((partial_run.right(), partial_run.bottom())),
            ),
            "nested partial scroll must retain text selection hit metadata"
        );
    }

    fn nested_text_run<'a>(
        canvas: &'a Canvas,
        description: &str,
    ) -> &'a crate::visual::SelectableTextRun {
        let runs: Vec<_> = canvas
            .text_runs()
            .iter()
            .filter(|run| run.text() == "nested phase-aware scroll content")
            .collect();
        assert_eq!(1, runs.len(), "{description} must expose the nested text");
        runs[0]
    }
}
