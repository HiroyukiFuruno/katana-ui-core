use super::*;

#[test]
fn physical_scroll_extent_uses_scaled_endpoint_difference() {
    assert_eq!(2, physical_scroll_extent(1.0, 1.0, 1.25));
    assert_eq!(1, physical_scroll_extent(1.0, 1.0, 1.5));
    assert_eq!(1, physical_scroll_extent(0.0, 1.0, 1.25));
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
    let full = render_full_partial_media_frame(&renderer, &media_frame, area, palette, source_y);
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

pub(super) fn render_full_partial_media_frame(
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

pub(super) fn assert_partial_media_frame_crop(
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
fn nested_fractional_partial_node_matches_full_crop_and_rebases_text_runs() {
    let (renderer, palette, area) = render_context();
    let node = UiNode::new(UiNodeKind::Column, "")
        .child(Text::new("nested selectable text"))
        .child(Text::new("second line"));
    let source_y = 0.75;
    let mut parent =
        Canvas::new_scaled_with_logical_phase(96, 48, 1.25, 2, 1.0, palette.background);
    let full = render_full_nested_partial_node(&renderer, &node, &parent, area, palette, source_y);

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
