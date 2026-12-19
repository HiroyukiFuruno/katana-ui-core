use super::*;

pub(super) fn render_container_at(
    renderer: &UiTreeCanvasRenderer,
    node: &UiNode,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
    y: f32,
) -> Canvas {
    let mut canvas = Canvas::new_scaled(
        CONTAINER_CANVAS_WIDTH,
        CONTAINER_CANVAS_HEIGHT,
        ACCORDION_SCALE,
        palette.background,
    );
    let mut logical_y = y;
    renderer.draw_container_with_logical_cursor(
        &mut canvas,
        node,
        0,
        &mut logical_y,
        area,
        palette,
    );
    canvas
}

#[test]
fn fixed_height_container_clip_keeps_fractional_start_and_end_boundaries() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::new(theme);
    let node = UiNode::new(UiNodeKind::Card, "")
        .height(UiDimension::px(10))
        .child(UiNode::new(UiNodeKind::Button, "button").height(UiDimension::px(20)));
    let mut canvas = Canvas::new_scaled(180, 80, 2.0, palette.background);
    let mut logical_y = 31.5;
    renderer.draw_container_with_logical_cursor(
        &mut canvas,
        &node,
        0,
        &mut logical_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 180,
            height: 80,
            scroll_y: 0.0,
        },
        palette,
    );

    let width = canvas.width();
    let child_x = 32;
    assert_ne!(
        palette.selection,
        canvas.pixels()[62 * width + child_x],
        "the child must remain clipped before the physical fractional boundary"
    );
    assert_eq!(
        palette.selection,
        canvas.pixels()[63 * width + child_x],
        "the child must start on the physical fractional boundary"
    );
    assert_eq!(
        palette.selection,
        canvas.pixels()[82 * width + child_x],
        "the clip must retain the final physical row of a 10px region from 31.5px"
    );
    assert_ne!(
        palette.selection,
        canvas.pixels()[83 * width + child_x],
        "the child must be clipped after the 10px fractional region"
    );
}

#[test]
fn fixed_labeled_padded_container_clips_label_and_children_at_its_fractional_bottom() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::new(theme);
    let node = UiNode::new(UiNodeKind::Card, "Card label")
        .common(
            UiCommonProps::default()
                .height(UiDimension::px(10))
                .padding(UiEdgeInsets::axis(UiDimension::px(3), UiDimension::px(2))),
        )
        .child(UiNode::new(UiNodeKind::Button, "child").height(UiDimension::px(20)));
    let mut canvas = Canvas::new_scaled(180, 80, 2.0, palette.background);
    let mut logical_y = 31.5;
    renderer.draw_container_with_logical_cursor(
        &mut canvas,
        &node,
        0,
        &mut logical_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 180,
            height: 80,
            scroll_y: 0.0,
        },
        palette,
    );

    assert_eq!(41.5, logical_y);
    let physical_bottom = 83;
    assert!(
        canvas.pixels()[physical_bottom * canvas.width()..]
            .iter()
            .all(|pixel| *pixel == palette.background),
        "a fixed container's label, padding, and child must all remain below its fractional bottom clip"
    );
    assert_eq!(
        0,
        canvas.text_runs().len(),
        "a label extending beyond the 10px fixed container must not leave selectable bounds"
    );
    assert_eq!(
        None,
        canvas.copy_text_in_selection(Some((0, 63)), Some((100, physical_bottom))),
        "the clipped label must not be copied from an invisible selection range"
    );
}

#[test]
fn auto_height_labeled_container_renders_label_without_fixed_clip() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::new(theme);
    let node = UiNode::new(UiNodeKind::Card, "Auto-height label");
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 180,
        height: 80,
        scroll_y: 0.0,
    };
    let mut canvas = Canvas::new(180, 80, palette.background);
    let mut logical_y = 0.0;

    renderer.draw_container_with_logical_cursor(
        &mut canvas,
        &node,
        0,
        &mut logical_y,
        area,
        palette,
    );

    assert!(logical_y > 0.0);
    assert!(
        canvas
            .pixels()
            .iter()
            .any(|pixel| *pixel != palette.background)
    );
}
