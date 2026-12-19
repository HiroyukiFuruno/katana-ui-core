use super::*;

#[test]
fn auto_hover_text_child_requires_an_automatic_single_text_surface() {
    let automatic = auto_hover_text_surface(UiDimension::Auto, vec![text_child()]);

    assert_eq!(
        Some(UiNodeKind::Text),
        auto_hover_text_child(&automatic).map(UiNode::kind)
    );
    assert!(auto_hover_text_child(&UiNode::new(UiNodeKind::Button, "button")).is_none());
    assert!(auto_hover_text_child(&UiNode::new(UiNodeKind::Stack, "")).is_none());
    assert!(
        auto_hover_text_child(&auto_hover_text_surface(
            UiDimension::Px(EXPLICIT_HEIGHT),
            vec![text_child()]
        ))
        .is_none()
    );
    assert!(
        auto_hover_text_child(&auto_hover_text_surface(UiDimension::Auto, Vec::new())).is_none()
    );
    assert!(
        auto_hover_text_child(&auto_hover_text_surface(
            UiDimension::Auto,
            vec![text_child(), text_child()]
        ))
        .is_none()
    );
    assert!(
        auto_hover_text_child(&auto_hover_text_surface(
            UiDimension::Auto,
            vec![UiNode::new(UiNodeKind::Divider, "divider")]
        ))
        .is_none()
    );
}

#[test]
fn logical_height_delegates_only_automatic_hover_text_surfaces() {
    let renderer =
        UiTreeCanvasRenderer::with_document_typography(
            ThemeSnapshot::dark(),
            UiTreeDocumentTypography::new().with_body_baseline(
                UiTreeTextRoleBaselineTypography::new(14.0, FRACTIONAL_LINE_BOX, 16.0),
            ),
        );
    let theme = ThemeSnapshot::dark();
    let automatic = auto_hover_text_surface(UiDimension::Auto, vec![text_child()]);
    let explicit = auto_hover_text_surface(UiDimension::Px(EXPLICIT_HEIGHT), vec![text_child()]);

    assert_eq!(
        FRACTIONAL_LINE_BOX,
        logical_node_height(
            &renderer,
            renderer.text_context(
                crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette::from_theme(&theme)
            ),
            &automatic,
            0,
            area(),
        )
    );
    assert_eq!(
        f32::from(EXPLICIT_HEIGHT),
        logical_node_height(
            &renderer,
            renderer.text_context(
                crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette::from_theme(&theme)
            ),
            &explicit,
            0,
            area(),
        )
    );
}

#[test]
fn partial_hover_text_clips_pixels_to_the_target_and_preserves_two_following_glyphs() {
    let host =
        UiTreeSurfaceHost::with_document_typography(
            ThemeSnapshot::dark(),
            UiTreeDocumentTypography::new().with_body_baseline(
                UiTreeTextRoleBaselineTypography::new(14.0, FRACTIONAL_LINE_BOX, 16.0),
            ),
        );
    let normal = partial_scroll_tree(false);
    let hovered = partial_scroll_tree(true);
    let normal_hits = host.viewport_node_hits(normal.root(), area());
    let target = node_rect(&normal_hits, "target");
    let first_following = node_rect(&normal_hits, "following");
    let second_following = node_rect(&normal_hits, "following-second");
    let mut normal_canvas = Canvas::new(AREA_WIDTH, AREA_HEIGHT, 0);
    let mut hovered_canvas = Canvas::new(AREA_WIDTH, AREA_HEIGHT, 0);

    host.render(&mut normal_canvas, normal.root(), area());
    host.render(&mut hovered_canvas, hovered.root(), area());

    assert_hover_diff_stays_inside_target(&normal_canvas, &hovered_canvas, target);
    assert_canvas_rect_is_unchanged(&normal_canvas, &hovered_canvas, first_following);
    assert_canvas_rect_is_unchanged(&normal_canvas, &hovered_canvas, second_following);
}

pub(super) fn auto_hover_text_surface(height: UiDimension, children: Vec<UiNode>) -> UiNode {
    children.into_iter().fold(
        UiNode::new(UiNodeKind::Stack, "")
            .height(height)
            .visual_role(UiVisualRole::HoverSurface),
        UiNode::child,
    )
}

pub(super) fn text_child() -> UiNode {
    UiNode::from(Text::new("Text").text_role("body"))
}

pub(super) fn partial_scroll_text(node_id: &str) -> UiNode {
    UiNode::from(Text::new("Text").text_role("body")).stable_node_id(UiNodeId::new(node_id))
}

pub(super) fn assert_hover_diff_stays_inside_target(
    normal: &Canvas,
    hovered: &Canvas,
    target: crate::raster_host::UiTreeHitRect,
) {
    let mut differences_inside_target = 0;
    for (index, (normal_pixel, hovered_pixel)) in
        normal.pixels().iter().zip(hovered.pixels()).enumerate()
    {
        if normal_pixel == hovered_pixel {
            continue;
        }
        let x = index % AREA_WIDTH;
        let y = index / AREA_WIDTH;
        assert!(
            x >= target.x
                && x < target.x.saturating_add(target.width)
                && y >= target.y
                && y < target.y.saturating_add(target.height),
            "partial hover must not paint outside the target"
        );
        differences_inside_target += 1;
    }
    assert!(
        differences_inside_target > 0,
        "partial hover must paint inside the target"
    );
}

pub(super) fn area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: AREA_WIDTH,
        height: AREA_HEIGHT,
        scroll_y: 0.0,
    }
}
