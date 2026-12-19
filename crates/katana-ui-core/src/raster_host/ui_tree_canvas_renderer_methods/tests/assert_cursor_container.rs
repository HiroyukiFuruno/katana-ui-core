use super::*;

pub(super) fn assert_fixed_container_cursor(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    palette: UiTreeCanvasPalette,
) {
    let fixed = UiNode::new(UiNodeKind::Column, "fixed")
        .height(UiDimension::px(24))
        .child(UiNode::new(UiNodeKind::Text, "first"))
        .child(UiNode::new(UiNodeKind::Text, "second"));
    let mut y = 0;
    renderer.draw_container(
        canvas,
        &fixed,
        0,
        &mut y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 180,
            height: 24,
            scroll_y: 0.0,
        },
        palette,
    );
}

pub(super) fn assert_labeled_container_cursor(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    palette: UiTreeCanvasPalette,
) {
    let labeled = UiNode::new(UiNodeKind::Card, "labeled");
    let mut labeled_y = 0;
    renderer.draw_container(
        canvas,
        &labeled,
        0,
        &mut labeled_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 180,
            height: 40,
            scroll_y: 0.0,
        },
        palette,
    );
    assert!(labeled_y >= TEXT_HEIGHT);
}

pub(super) fn assert_offscreen_container_cursor(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    palette: UiTreeCanvasPalette,
) {
    let offscreen =
        UiNode::new(UiNodeKind::Column, "").child(UiNode::new(UiNodeKind::Button, "outside"));
    let mut offscreen_y = 0;
    renderer.draw_container(
        canvas,
        &offscreen,
        0,
        &mut offscreen_y,
        UiTreeRenderArea {
            x: 0,
            y: 70,
            width: 180,
            height: 5,
            scroll_y: 0.0,
        },
        palette,
    );
    assert!(offscreen_y > 0);
}

pub(super) fn assert_overlay_cursor_paths(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    palette: UiTreeCanvasPalette,
) {
    let overlay = UiNode::new(UiNodeKind::Stack, "")
        .height(UiDimension::px(20))
        .child(UiNode::new(UiNodeKind::Button, "absolute").position(UiPosition::Absolute));
    let mut overlay_y = 100;
    renderer.draw_overlay_stack(
        canvas,
        &overlay,
        0,
        &mut overlay_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 180,
            height: 20,
            scroll_y: 0.0,
        },
        palette,
    );
    assert_eq!(120, overlay_y);

    let mut clipped_canvas = Canvas::new(180, 24, palette.background);
    let mut clipped_y = 0;
    renderer.draw_overlay_stack(
        &mut clipped_canvas,
        &overlay,
        0,
        &mut clipped_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 180,
            height: 20,
            scroll_y: 20.0,
        },
        palette,
    );
    assert_eq!(20, clipped_y);
    assert!(
        clipped_canvas
            .pixels()
            .iter()
            .all(|pixel| *pixel == palette.background)
    );
}

pub(super) fn assert_empty_overlay_cursor_path(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    palette: UiTreeCanvasPalette,
) {
    let mut empty_overlay_y = 0;
    renderer.draw_overlay_stack(
        canvas,
        &UiNode::new(UiNodeKind::Stack, ""),
        0,
        &mut empty_overlay_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 180,
            height: 40,
            scroll_y: 0.0,
        },
        palette,
    );
    assert_eq!(TEXT_HEIGHT, empty_overlay_y);
}
