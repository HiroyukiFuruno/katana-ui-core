use super::*;

use crate::test_assert::KucTestExpect;

#[test]
fn tree_canvas_draws_indent_lines_when_line_display_is_enabled() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(240, 80, palette.background);
    let root = UiNode::new(UiNodeKind::TreeView, "").tree(nested_tree_nodes(true));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 240,
            height: 80,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(palette.muted_border), pixel_at(&canvas, 6, 28));
    assert_eq!(Some(palette.muted_border), pixel_at(&canvas, 18, 52));
}

#[test]
fn tree_canvas_omits_indent_lines_when_line_display_is_disabled() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(240, 80, palette.background);
    let root = UiNode::new(UiNodeKind::TreeView, "").tree(nested_tree_nodes(false));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 240,
            height: 80,
            scroll_y: 0.0,
        },
    );

    assert_ne!(Some(palette.muted_border), pixel_at(&canvas, 8, 28));
    assert_ne!(Some(palette.muted_border), pixel_at(&canvas, 24, 52));
}

#[path = "ui_tree_canvas_tree_tests/tree_canvas_kdv.rs"]
mod tree_canvas_kdv;
