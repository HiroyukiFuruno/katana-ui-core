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
    let source_y = source_y.max(0.0);
    if source_y >= node_height as f32 {
        return;
    }
    if node.kind() == UiNodeKind::ImageSurface {
        draw_partially_visible_image_node(renderer, canvas, node, x, source_y, area, palette);
        return;
    }
    if can_render_partial_hover_text_surface(node) {
        draw_partially_visible_hover_text_surface(
            renderer,
            canvas,
            node,
            x,
            source_y,
            area,
            palette,
            node_height,
        );
        return;
    }
    if can_render_partial_media_frame_stack(node) {
        draw_partially_visible_media_frame_stack(
            renderer,
            canvas,
            node,
            x,
            node_height,
            source_y,
            area,
            palette,
        );
        return;
    }
    generic::draw_partially_visible_node(
        renderer,
        canvas,
        node,
        x,
        node_height,
        source_y,
        area,
        palette,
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

fn partial_node_temp_height(node: &UiNode, node_height: usize, viewport_height: usize) -> usize {
    if can_render_partial_node_in_viewport(node) {
        return viewport_height.max(1);
    }
    if node.props().visual_role == UiVisualRole::HoverSurface {
        return node_height
            .saturating_add(HOVER_SURFACE_PARTIAL_CLIP_GUARD)
            .max(1);
    }
    node_height.max(1)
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

fn can_render_partial_node_in_viewport(node: &UiNode) -> bool {
    matches!(node.kind(), UiNodeKind::Text | UiNodeKind::ImageSurface)
        || can_render_partial_media_frame_stack(node)
}

fn can_render_partial_hover_text_surface(node: &UiNode) -> bool {
    node.kind() == UiNodeKind::Stack
        && node.props().visual_role == UiVisualRole::HoverSurface
        && node.children().len() == 1
        && node
            .children()
            .first()
            .is_some_and(|child| child.kind() == UiNodeKind::Text)
}

fn hover_surface_width(node: &UiNode, x: usize, area: UiTreeRenderArea) -> usize {
    match node.props().common.width {
        UiDimension::Px(width) if width > 0 => usize::from(width),
        _ => remaining_width(area, x),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use katana_ui_core::atom::Text;
    use katana_ui_core::render_model::UiPosition;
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
    fn fractional_cursor_origin_is_included_in_partial_canvas_phase() {
        let (_, palette, area) = render_context();
        let mut canvas =
            Canvas::new_scaled_with_logical_phase(96, 48, 1.25, 0, 1.0, palette.background);

        assert_eq!(3.0, partial_canvas_phase(&canvas, area, 1.0));
        canvas.with_fractional_y_origin(0.5, 0, |canvas| {
            assert_eq!(3.5, partial_canvas_phase(canvas, area, 1.0));
        });
        assert_eq!(3.0, partial_canvas_phase(&canvas, area, 1.0));
    }

    #[test]
    fn partial_renderer_covers_noop_image_hover_and_generic_nodes() {
        let (renderer, palette, area) = render_context();
        let mut canvas = Canvas::new(96, 48, palette.background);
        let text: UiNode = Text::new("partial text").into();

        draw_partially_visible_node(&renderer, &mut canvas, &text, 8, 20, 20.0, area, palette);
        assert_canvas_is_background(&canvas, palette);

        let image = UiNode::new(UiNodeKind::ImageSurface, "");
        draw_partially_visible_node(&renderer, &mut canvas, &image, 8, 20, 1.0, area, palette);

        let hover = UiNode::new(UiNodeKind::Stack, "")
            .visual_role(UiVisualRole::HoverSurface)
            .width(UiDimension::Px(30))
            .child(Text::new("hover"));
        draw_partially_visible_node(&renderer, &mut canvas, &hover, 8, 24, 4.0, area, palette);
        assert_canvas_contains_rendered_content(&canvas, palette);

        draw_remaining_partial_nodes(&renderer, &mut canvas, &text, &hover, area, palette);
    }

    fn assert_canvas_is_background(canvas: &Canvas, palette: UiTreeCanvasPalette) {
        assert!(
            canvas
                .pixels()
                .iter()
                .all(|pixel| *pixel == palette.background)
        );
    }

    fn assert_canvas_contains_rendered_content(canvas: &Canvas, palette: UiTreeCanvasPalette) {
        assert!(
            canvas
                .pixels()
                .iter()
                .any(|pixel| *pixel != palette.background)
        );
    }

    fn draw_remaining_partial_nodes(
        renderer: &UiTreeCanvasRenderer,
        canvas: &mut Canvas,
        text: &UiNode,
        hover: &UiNode,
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
            renderer, canvas, hover, 8, 0.0, area, palette, 0,
        );
    }

    #[test]
    fn physical_scroll_extent_uses_scaled_endpoint_difference() {
        assert_eq!(2, physical_scroll_extent(1.0, 1.0, 1.25));
        assert_eq!(1, physical_scroll_extent(1.0, 1.0, 1.5));
        assert_eq!(1, physical_scroll_extent(0.0, 1.0, 1.25));
    }

    #[test]
    fn partial_canvas_preserves_destination_phase_at_fractional_scale() {
        let canvas = Canvas::new_scaled_with_logical_phase(1, 1, 1.25, 1, 1.0, 0);

        assert_eq!(2, canvas.width());
        assert_eq!(2, canvas.height());
        assert_eq!(2, canvas.fractional_to_physical_y(1.0));
    }

    #[test]
    fn partial_canvas_applies_phase_to_fractional_logical_rectangles() {
        let canvas = Canvas::new_scaled_with_logical_phase(1, 2, 1.25, 1, 1.0, 0);
        let clip = canvas
            .visible_rect_at_logical_y(0, 1.0, 1, 1.0)
            .expect("the phased local span must remain visible");

        assert_eq!(2, clip.y);
        assert_eq!(1, clip.height);
    }

    #[test]
    fn partial_canvas_uses_node_origin_phase_after_scrolling() {
        let canvas = Canvas::new_scaled_with_logical_phase(1, 2, 1.25, 1, 0.0, 0);

        assert_eq!(1, canvas.fractional_to_physical_y(1.0));
        assert_eq!(3, canvas.fractional_to_physical_y(2.0));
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
        assert_eq!(
            partial_node_inner_scroll_y(&media_frame, 0.5),
            0.5,
            "partial rendering must preserve the logical source offset until a pixel row is indexed"
        );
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
    fn scale_two_fractional_partial_media_frame_matches_the_full_physical_crop() {
        let (renderer, palette, area) = render_context();
        let overlay = UiNode::new(UiNodeKind::Button, "overlay")
            .position(UiPosition::Absolute)
            .width(UiDimension::Px(10))
            .height(UiDimension::Px(10));
        let media_frame = UiNode::new(UiNodeKind::Stack, "")
            .visual_role(UiVisualRole::MediaFrame)
            .child(Text::new("body"))
            .child(overlay);
        let source_y = 0.75;
        let full =
            render_full_partial_media_frame(&renderer, &media_frame, area, palette, source_y);
        let mut partial = Canvas::new_scaled(96, 48, 2.0, palette.background);
        draw_partially_visible_node(
            &renderer,
            &mut partial,
            &media_frame,
            8,
            30,
            source_y,
            area,
            palette,
        );

        let physical_source_y = full.fractional_to_physical_y(source_y);
        assert_eq!(
            1, physical_source_y,
            "the node-origin phase determines the physical source offset"
        );
        assert_partial_media_frame_crop(&full, &partial, area, physical_source_y);
    }

    fn render_full_partial_media_frame(
        renderer: &UiTreeCanvasRenderer,
        media_frame: &UiNode,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
        source_y: f32,
    ) -> Canvas {
        let mut full = Canvas::new_scaled_with_logical_phase(
            area.width,
            30,
            2.0,
            area.x,
            area.y as f64 - f64::from(source_y),
            palette.background,
        );
        let mut full_y = 0;
        renderer.render_node(
            &mut full,
            media_frame,
            4,
            &mut full_y,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: area.width,
                height: 30,
                scroll_y: 0.0,
            },
            palette,
        );
        full
    }

    fn assert_partial_media_frame_crop(
        full: &Canvas,
        partial: &Canvas,
        area: UiTreeRenderArea,
        physical_source_y: usize,
    ) {
        let physical_dest_x = physical_scroll_offset(area.x as f32, 2.0);
        let physical_dest_y = physical_scroll_offset(area.y as f32, 2.0);
        for y in 0..full.height().saturating_sub(physical_source_y) {
            for x in 0..full.width() {
                assert_eq!(
                    full.pixels()[(physical_source_y + y) * full.width() + x],
                    partial.pixels()[(physical_dest_y + y) * partial.width() + physical_dest_x + x],
                    "partial media frame differs from the full physical crop at x={x}, y={y}"
                );
            }
        }
    }

    #[test]
    fn scale_two_partial_text_keeps_selection_runs_in_logical_coordinates() {
        let (renderer, palette, area) = render_context();
        let mut canvas = Canvas::new_scaled(96, 48, 2.0, palette.background);
        let text: UiNode = Text::new("selectable partial text").into();

        draw_partially_visible_node(&renderer, &mut canvas, &text, 8, 24, 0.0, area, palette);

        let run = canvas
            .text_runs()
            .iter()
            .find(|run| run.text() == "selectable partial text")
            .expect("partial text must remain selectable after the physical pixel blit");
        assert_eq!(8, run.x());
        assert_eq!(3, run.y());
        assert_eq!(
            Some("selectable partial text".to_string()),
            canvas.copy_text_in_selection(
                Some((run.x(), run.y() + run.height() / 2)),
                Some((run.right(), run.y() + run.height() / 2)),
            )
        );
    }

    #[test]
    fn nested_fractional_partial_node_matches_full_crop_and_rebases_text_runs() {
        let (renderer, palette, area) = render_context();
        let node = UiNode::new(UiNodeKind::Column, "")
            .child(Text::new("nested selectable text"))
            .child(Text::new("second line"));
        let source_y = 0.75;
        let mut parent =
            Canvas::new_scaled_with_logical_phase(96, 48, 1.25, 2, 1.0, palette.background);
        let full =
            render_full_nested_partial_node(&renderer, &node, &parent, area, palette, source_y);

        draw_partially_visible_node(
            &renderer,
            &mut parent,
            &node,
            8,
            24,
            source_y,
            area,
            palette,
        );

        assert_nested_partial_crop(&full, &parent, area, source_y);
        assert_rebased_selectable_run(&full, &parent, area, source_y);
    }

    fn render_full_nested_partial_node(
        renderer: &UiTreeCanvasRenderer,
        node: &UiNode,
        parent: &Canvas,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
        source_y: f32,
    ) -> Canvas {
        let mut full = Canvas::new_scaled_with_logical_phase(
            area.width,
            24,
            1.25,
            parent.logical_phase_x().saturating_add(area.x),
            parent.effective_logical_phase_y() + area.y as f64 - f64::from(source_y),
            palette.background,
        );
        let mut full_y = 0;
        renderer.render_node(
            &mut full,
            node,
            4,
            &mut full_y,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: area.width,
                height: 24,
                scroll_y: 0.0,
            },
            palette,
        );
        full
    }

    fn assert_nested_partial_crop(
        full: &Canvas,
        parent: &Canvas,
        area: UiTreeRenderArea,
        source_y: f32,
    ) {
        let source_physical_y = full.fractional_to_physical_y(source_y);
        let dest_x = parent.to_physical_x(area.x);
        let dest_y = parent.to_physical_y(area.y);
        let copy_width = full.width().min(parent.width().saturating_sub(dest_x));
        let copy_height = full
            .height()
            .saturating_sub(source_physical_y)
            .min(parent.height().saturating_sub(dest_y));
        for y in 0..copy_height {
            for x in 0..copy_width {
                assert_eq!(
                    full.pixels()[(source_physical_y + y) * full.width() + x],
                    parent.pixels()[(dest_y + y) * parent.width() + dest_x + x],
                    "nested partial differs from full crop at x={x}, y={y}"
                );
            }
        }
    }

    fn assert_rebased_selectable_run(
        full: &Canvas,
        parent: &Canvas,
        area: UiTreeRenderArea,
        source_y: f32,
    ) {
        let source_run = full
            .text_runs()
            .iter()
            .find(|run| run.text() == "nested selectable text")
            .expect("full render must expose a selectable run");
        let target_run = parent
            .text_runs()
            .iter()
            .find(|run| run.text() == "nested selectable text")
            .expect("partial render must retain the selectable run");
        assert_eq!(area.x + source_run.x(), target_run.x());
        assert_eq!(
            area.y + (source_run.y() as f32 - source_y).round().max(0.0) as usize,
            target_run.y(),
            "selection metadata must use the logical destination, not physical scale division"
        );
        assert_eq!(source_run.width(), target_run.width());
        assert_eq!(source_run.height(), target_run.height());
    }
}
