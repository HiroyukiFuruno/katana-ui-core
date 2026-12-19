use super::*;

#[test]
fn scroll_area_button_hit_rect_uses_rendered_child_origin_without_container_indent() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(220, 80, palette.background);
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 220,
            viewport_height: 80,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::from(Button::new("zoom"))
                .width(UiDimension::px(44))
                .height(UiDimension::px(44))
                .host_action(UiHostActionSpec::command("surface.action.primary", "open")),
        );
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 220,
        height: 80,
        scroll_y: 0.0,
    };

    let hits = UiTreeHostActionHitCollector::collect(&root, area);
    UiTreeCanvasRenderer::new(theme).render(&mut canvas, &root, area);

    let (min_x, min_y, width, height) =
        bounds_for_color(&canvas, palette.selection).kuc_expect("expected a painted button area");
    assert_eq!(min_x, hits[0].rect.x);
    assert_eq!(min_y, hits[0].rect.y);
    assert_eq!(width, hits[0].rect.width);
    assert_eq!(height, hits[0].rect.height);
}

#[test]
fn scroll_area_button_hit_rects_follow_rendered_scroll_offset() {
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 120,
            viewport_height: 20,
            offset_y: 20,
            content_height: 40,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(
                    UiNode::from(Button::new("first"))
                        .width(UiDimension::px(80))
                        .height(UiDimension::px(20))
                        .host_action(UiHostActionSpec::command("first", "first")),
                )
                .child(
                    UiNode::from(Button::new("second"))
                        .width(UiDimension::px(80))
                        .height(UiDimension::px(20))
                        .host_action(UiHostActionSpec::command("second", "second")),
                ),
        );

    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: 4,
            y: 8,
            width: 120,
            height: 20,
            scroll_y: 0.0,
        },
    );

    assert_eq!(1, hits.len());
    assert_eq!("second", hits[0].action.action_id);
    assert_eq!(
        UiTreeHitRect {
            x: 4,
            y: 8,
            width: 80,
            height: 20,
        },
        hits[0].rect
    );
}

pub(super) fn assert_scrolled_render_uses_viewport_origin(
    renderer: &UiTreeCanvasRenderer,
    root: &UiNode,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
    hit: &UiTreeHostActionHit,
) {
    const CANVAS_WIDTH: usize = 180;
    const CANVAS_HEIGHT: usize = 120;
    let mut canvas = Canvas::new(CANVAS_WIDTH, CANVAS_HEIGHT, palette.background);
    renderer.render(&mut canvas, root, area);
    assert_eq!(
        palette.selection,
        canvas.pixels()[hit.rect.y * canvas.width() + hit.rect.x]
    );
    assert_eq!(
        palette.background,
        canvas.pixels()[hit.rect.y.saturating_sub(1) * canvas.width() + hit.rect.x]
    );
}

#[test]
fn container_padding_offsets_hit_rect_like_rendered_child_origin() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(220, 100, palette.background);
    let root = UiNode::new(UiNodeKind::Column, "")
        .common(UiCommonProps::default().padding(UiEdgeInsets {
            top: UiDimension::px(12),
            right: UiDimension::px(8),
            bottom: UiDimension::px(4),
            left: UiDimension::px(16),
        }))
        .child(
            UiNode::from(Button::new("zoom"))
                .width(UiDimension::px(44))
                .height(UiDimension::px(44))
                .host_action(UiHostActionSpec::command("surface.action.primary", "open")),
        );
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 220,
        height: 100,
        scroll_y: 0.0,
    };

    let hits = UiTreeHostActionHitCollector::collect(&root, area);
    UiTreeCanvasRenderer::new(theme).render(&mut canvas, &root, area);

    let (min_x, min_y, width, height) =
        bounds_for_color(&canvas, palette.selection).kuc_expect("expected a painted button area");
    assert_eq!(min_x, hits[0].rect.x);
    assert_eq!(min_y, hits[0].rect.y);
    assert_eq!(width, hits[0].rect.width);
    assert_eq!(height, hits[0].rect.height);
}
