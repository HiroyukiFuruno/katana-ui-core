use super::*;

use crate::test_assert::KucTestExpect;

#[test]
fn nested_list_markers_switch_shape_by_depth() {
    let theme = ThemeSnapshot::light();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(180, 120, palette.background);
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(
            UiNode::new(UiNodeKind::Text, "  ")
                .text(UiTextProps {
                    role: "list-marker".to_string(),
                    ..UiTextProps::default()
                })
                .common(list_depth_common(1))
                .height(UiDimension::Px(46)),
        )
        .child(
            UiNode::new(UiNodeKind::Text, "  ")
                .text(UiTextProps {
                    role: "list-marker".to_string(),
                    ..UiTextProps::default()
                })
                .common(list_depth_common(2))
                .height(UiDimension::Px(46)),
        );

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 56,
            y: 0,
            width: 124,
            height: 120,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(palette.background), pixel_at(&canvas, 70, 17));
    assert_eq!(Some(palette.text), pixel_at(&canvas, 70, 13));
    assert_eq!(Some(palette.text), pixel_at(&canvas, 67, 60));
}

#[test]
fn layout_container_respects_explicit_padding_for_document_surface() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(160, 80, palette.background);
    let root = UiNode::new(UiNodeKind::Column, "")
        .common(
            katana_ui_core::render_model::UiCommonProps::default().padding(UiEdgeInsets {
                top: UiDimension::Px(12),
                right: UiDimension::Px(0),
                bottom: UiDimension::Px(0),
                left: UiDimension::Px(24),
            }),
        )
        .child(UiNode::new(UiNodeKind::Text, "Body"));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 160,
            height: 80,
            scroll_y: 0.0,
        },
    );

    let first_x = leftmost_content_x(&canvas, palette.background)
        .kuc_expect("padded child text should render");
    assert!(
        (24..=32).contains(&first_x),
        "padding left must not be ignored: {first_x}"
    );
    let first_row = first_row_for_non_background(&canvas, palette.background)
        .kuc_expect("padded child text should render");
    assert!(
        first_row >= 12,
        "padding top must not be ignored: {first_row}"
    );
}

#[test]
fn layout_container_padding_limits_child_background_width() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(160, 64, palette.background);
    let root = UiNode::new(UiNodeKind::Column, "")
        .common(
            katana_ui_core::render_model::UiCommonProps::default().padding(UiEdgeInsets {
                top: UiDimension::Px(0),
                right: UiDimension::Px(24),
                bottom: UiDimension::Px(0),
                left: UiDimension::Px(24),
            }),
        )
        .child(UiNode::new(UiNodeKind::Text, "code").text(UiTextProps {
            role: "code".to_string(),
            ..UiTextProps::default()
        }));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 160,
            height: 64,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(palette.code_background), pixel_at(&canvas, 24, 0));
    assert_eq!(Some(palette.background), pixel_at(&canvas, 159, 0));
}

#[path = "ui_tree_canvas_document_list_layout_tests/text_list_marker.rs"]
mod text_list_marker;
