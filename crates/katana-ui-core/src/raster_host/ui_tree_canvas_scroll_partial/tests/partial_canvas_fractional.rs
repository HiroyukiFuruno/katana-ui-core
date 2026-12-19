use super::*;

pub(super) fn render_context() -> (UiTreeCanvasRenderer, UiTreeCanvasPalette, UiTreeRenderArea) {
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

pub(super) fn assert_canvas_is_background(canvas: &Canvas, palette: UiTreeCanvasPalette) {
    assert!(
        canvas
            .pixels()
            .iter()
            .all(|pixel| *pixel == palette.background)
    );
}

pub(super) fn assert_canvas_contains_rendered_content(
    canvas: &Canvas,
    palette: UiTreeCanvasPalette,
) {
    assert!(
        canvas
            .pixels()
            .iter()
            .any(|pixel| *pixel != palette.background)
    );
}

pub(super) fn draw_remaining_partial_nodes(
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

    let empty_hover = UiNode::new(UiNodeKind::Stack, "").visual_role(UiVisualRole::HoverSurface);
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
    draw_partially_visible_hover_text_surface(renderer, canvas, hover, 8, 0.0, area, palette, 0);
}

#[test]
fn partial_canvas_preserves_destination_phase_at_fractional_scale() {
    let canvas = Canvas::new_scaled_with_logical_phase(1, 1, 1.25, 1, 1.0, 0);

    assert_eq!(2, canvas.width());
    assert_eq!(2, canvas.height());
    assert_eq!(2, canvas.fractional_to_physical_y(1.0));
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
