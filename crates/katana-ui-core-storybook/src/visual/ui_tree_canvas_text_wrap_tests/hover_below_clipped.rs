use super::*;

#[test]
fn clipped_hover_surface_does_not_paint_child_below_explicit_height() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(180, 80, palette.background);
    let surface = UiNode::new(UiNodeKind::Stack, "")
        .visual_role(UiVisualRole::HoverSurface)
        .height(UiDimension::Px(40))
        .child(Text::new(
            "Hover surface child must not bleed past clipped bounds",
        ));
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: WRAP_VIEWPORT_WIDTH as u32,
            viewport_height: WRAP_VIEWPORT_HEIGHT as u32,
            offset_y: WRAP_SCROLL_OFFSET_Y,
            content_height: WRAP_CONTENT_HEIGHT,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(UiNode::new(UiNodeKind::Stack, "").height(UiDimension::Px(22)))
                .child(surface),
        );

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 180,
            height: 80,
            scroll_y: 0.0,
        },
    );

    assert!(rect_has_content(&canvas, palette.background, 0, 0, 180, 20));
    assert!(
        !rect_has_content(&canvas, palette.background, 0, 20, 180, 42),
        "hover surface child pixels must be clipped to the visible surface height"
    );
}

#[test]
fn clipped_tree_hover_surface_does_not_paint_below_original_hit_height() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(180, 80, palette.background);
    let target: UiNode = Text::new("Hover target with explicit viewer row height").into();
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 180,
            viewport_height: 80,
            offset_y: 42,
            content_height: 90,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(
                    UiNode::new(UiNodeKind::Stack, "").height(UiDimension::Px(WRAP_SPACER_HEIGHT)),
                )
                .child(
                    target
                        .stable_node_id("hover-target")
                        .height(UiDimension::Px(WRAP_TARGET_HEIGHT)),
                ),
        );
    let tree = UiTree::new(root).with_hover_surface_for_node_id(Some(&"hover-target".into()));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        tree.root(),
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 180,
            height: 80,
            scroll_y: 0.0,
        },
    );

    assert!(rect_has_content(&canvas, palette.background, 0, 0, 180, 20));
    assert!(
        !rect_has_content(&canvas, palette.background, 0, 20, 180, 42),
        "tree hover surface must clip to the visible half of the original 40px hit"
    );
}

pub(super) fn scrolled_hover_target_tree(hovered: bool) -> UiTree {
    let target: UiNode = Text::new("5.5 Short + Long + Short Columns")
        .text_role("heading")
        .font_role("document-body")
        .text_spans(vec![
            UiTextSpan::plain("5.5"),
            UiTextSpan::plain(" Short + Long + Short Columns"),
        ])
        .into();
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: WRAP_VIEWPORT_WIDTH as u32,
            viewport_height: WRAP_VIEWPORT_HEIGHT as u32,
            offset_y: WRAP_SCROLL_OFFSET_Y,
            content_height: WRAP_CONTENT_HEIGHT,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(
                    UiNode::new(UiNodeKind::Stack, "").height(UiDimension::Px(WRAP_SPACER_HEIGHT)),
                )
                .child(
                    target
                        .stable_node_id("hover-target")
                        .height(UiDimension::Px(WRAP_TARGET_HEIGHT)),
                ),
        );
    let tree = UiTree::new(root);
    if hovered {
        tree.with_hover_surface_for_node_id(Some(&"hover-target".into()))
    } else {
        tree
    }
}
