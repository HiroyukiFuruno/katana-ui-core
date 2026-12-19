use super::*;

#[test]
fn deep_partial_image_scroll_renders_visible_slice_from_viewport_sized_canvas() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(
        IMAGE_TEST_VIEWPORT_WIDTH,
        IMAGE_TEST_VIEWPORT_HEIGHT,
        palette.background,
    );
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: IMAGE_TEST_VIEWPORT_WIDTH as u32,
            viewport_height: IMAGE_TEST_VIEWPORT_HEIGHT as u32,
            offset_y: IMAGE_TEST_SCROLL_Y,
            content_height: IMAGE_TEST_CONTENT_HEIGHT,
            ..UiScrollAreaProps::default()
        })
        .child(deep_scroll_image_node());

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: IMAGE_TEST_VIEWPORT_WIDTH,
            height: IMAGE_TEST_VIEWPORT_HEIGHT,
            scroll_y: 0.0,
        },
    );

    assert_eq!(
        Some(IMAGE_TEST_LOWER_COLOR),
        pixel_at(&canvas, IMAGE_TEST_SAMPLE_X, IMAGE_TEST_SAMPLE_Y),
        "deep partial image scroll must render the lower visible slice, not the image top"
    );
}

#[test]
fn partial_media_frame_stack_renders_visible_image_slice() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(
        IMAGE_TEST_VIEWPORT_WIDTH,
        IMAGE_TEST_VIEWPORT_HEIGHT,
        palette.background,
    );
    let root = media_frame_stack_with_overlay_control();

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: IMAGE_TEST_VIEWPORT_WIDTH,
            height: IMAGE_TEST_VIEWPORT_HEIGHT,
            scroll_y: IMAGE_TEST_SCROLL_Y as f32,
        },
    );

    assert_eq!(
        Some(IMAGE_TEST_LOWER_COLOR),
        pixel_at(&canvas, IMAGE_TEST_SAMPLE_X, IMAGE_TEST_SAMPLE_Y),
        "partial MediaFrame Stack must render the visible image slice, not the image top"
    );
}

#[test]
fn deep_scroll_absolute_overlay_hover_border_matches_host_action_hit_rect() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let root = deep_scroll_absolute_overlay_root();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: DEEP_OVERLAY_VIEWPORT_WIDTH,
        height: DEEP_OVERLAY_VIEWPORT_HEIGHT,
        scroll_y: DEEP_OVERLAY_SCROLL_Y as f32,
    };
    let hits = UiTreeSurfaceHost::new(theme.clone()).viewport_host_action_hits(&root, area);
    let hit = hits
        .iter()
        .find(|hit| hit.action.target.as_str() == DEEP_OVERLAY_BUTTON_ID)
        .kuc_expect("deep overlay host action hit must be present");
    let hovered =
        UiTree::new(root).with_hovered_node_id(Some(&UiNodeId::new(DEEP_OVERLAY_BUTTON_ID)));
    let mut canvas = Canvas::new(
        DEEP_OVERLAY_VIEWPORT_WIDTH,
        DEEP_OVERLAY_VIEWPORT_HEIGHT,
        palette.background,
    );

    UiTreeCanvasRenderer::new(theme).render(&mut canvas, hovered.root(), area);

    assert_eq!(
        Some(palette.visual.hover_border),
        pixel_at(&canvas, hit.rect.x, hit.rect.y),
        "deep overlay hover border must be painted at the same y as the KUC host action hit rect"
    );
}

pub(super) fn deep_scroll_image_node() -> UiNode {
    let image: UiNode = ImageSurface::from_rgba(
        "image",
        "image",
        IMAGE_TEST_VIEWPORT_WIDTH as u32,
        IMAGE_TEST_CONTENT_HEIGHT,
        test_striped_image_rgba(),
    )
    .kuc_expect("test image must be valid")
    .into();
    image.height(UiDimension::Px(IMAGE_TEST_CONTENT_HEIGHT as u16))
}

pub(super) fn media_frame_stack_with_overlay_control() -> UiNode {
    let image: UiNode = ImageSurface::from_rgba(
        "image",
        "image",
        IMAGE_TEST_VIEWPORT_WIDTH as u32,
        IMAGE_TEST_CONTENT_HEIGHT,
        test_striped_image_rgba(),
    )
    .kuc_expect("test image must be valid")
    .into();
    let image = image.height(UiDimension::Px(IMAGE_TEST_CONTENT_HEIGHT as u16));
    let control: UiNode = UiNode::from(Button::new("Z"))
        .position(UiPosition::Absolute)
        .width(UiDimension::Px(IMAGE_TEST_CONTROL_SIZE))
        .height(UiDimension::Px(IMAGE_TEST_CONTROL_SIZE));
    UiNode::from(Stack::new().child(image).child(control))
        .height(UiDimension::Px(IMAGE_TEST_CONTENT_HEIGHT as u16))
        .visual_role(UiVisualRole::MediaFrame)
}

pub(super) fn test_striped_image_rgba() -> Vec<u8> {
    striped_image_rgba(
        IMAGE_TEST_VIEWPORT_WIDTH,
        IMAGE_TEST_CONTENT_HEIGHT,
        IMAGE_TEST_RGBA_BYTES,
        IMAGE_TEST_UPPER_ROW_LIMIT,
        IMAGE_TEST_UPPER_RGBA,
        IMAGE_TEST_LOWER_RGBA,
    )
}
