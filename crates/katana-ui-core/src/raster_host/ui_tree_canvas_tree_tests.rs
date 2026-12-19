use super::ui_tree_canvas::is_outside_vertical_viewport;

use super::ui_tree_canvas_palette::UiTreeCanvasPalette;

use super::ui_tree_canvas_tree_test_support::TreeTestSupport;

use super::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};

use crate::test_assert::KucTestExpect;

use katana_ui_core::render_model::{UiNode, UiNodeKind, UiScrollAreaProps};

use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn tree_canvas_draws_tree_icons_as_primitives_not_literal_icon_ids() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(240, 48, palette.background);
    let mut props = TreeTestSupport::tree_nodes_for_test("src", false);
    props.icons_visible = true;
    props.directory_icon = "literal-folder-icon-id-must-not-render".to_string();
    let root = UiNode::new(UiNodeKind::TreeView, "").tree(props);

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 240,
            height: 48,
            scroll_y: 0.0,
        },
    );

    let rightmost = TreeTestSupport::rightmost_content_x(&canvas, palette.background)
        .kuc_expect("tree row should draw an icon and label");
    assert!(
        rightmost < 90,
        "tree icon identifier leaked into rendered label; rightmost content x={rightmost}"
    );
    assert!(TreeTestSupport::color_pixels_between_x(&canvas, palette.text, 0, 18) > 8);
}

#[test]
fn tree_canvas_omits_indent_lines_when_line_display_is_disabled() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(240, 80, palette.background);
    let root =
        UiNode::new(UiNodeKind::TreeView, "").tree(TreeTestSupport::nested_tree_nodes(false));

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

    assert_ne!(
        Some(palette.muted_border),
        TreeTestSupport::pixel_at(&canvas, 8, 28)
    );
    assert_ne!(
        Some(palette.muted_border),
        TreeTestSupport::pixel_at(&canvas, 24, 52)
    );
}

#[path = "ui_tree_canvas_tree_tests/tree_viewport_selection.rs"]
mod tree_viewport_selection;
