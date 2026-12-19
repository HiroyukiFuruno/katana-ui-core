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
fn partial_renderer_covers_noop_image_hover_and_generic_nodes() {
    let (renderer, palette, area) = render_context();
    let mut canvas = Canvas::new(96, 48, palette.background);
    let text: UiNode = Text::new("partial text").into();
    assert_out_of_range_partial_text_is_not_drawn(&renderer, &mut canvas, &text, area, palette);
    draw_partial_image_and_hover(&renderer, &mut canvas, area, palette);
    draw_partial_generic_and_empty_hover(&renderer, &mut canvas, &text, area, palette);
}

pub(super) fn assert_out_of_range_partial_text_is_not_drawn(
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

pub(super) fn draw_partial_image_and_hover(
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

pub(super) fn draw_partial_generic_and_empty_hover(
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

    let empty_hover = UiNode::new(UiNodeKind::Stack, "").visual_role(UiVisualRole::HoverSurface);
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
    draw_partially_visible_hover_text_surface(renderer, canvas, &hover, 8, 0.0, area, palette, 0);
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

pub(super) fn assert_nested_partial_matches_expected(expected: &Canvas, partial: &Canvas) {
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
