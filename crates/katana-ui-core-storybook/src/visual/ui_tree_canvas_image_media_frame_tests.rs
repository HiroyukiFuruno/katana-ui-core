use super::*;

use crate::test_assert::KucTestExpect;

#[test]
fn media_frame_scales_large_image_by_container_width_not_control_padding() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(16, 42, palette.background);
    let image: UiNode = ImageSurface::from_rgba(
        "media",
        "fingerprint",
        40,
        20,
        [0, 255, 0, 255].repeat(40 * 20),
    )
    .kuc_expect("valid image surface")
    .into();
    let root = image
        .height(UiDimension::Px(40))
        .visual_role(UiVisualRole::MediaFrame);

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 16,
            height: 42,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(palette.background), pixel_at(&canvas, 0, 15));
    assert_eq!(Some(0x00ff00), pixel_at(&canvas, 0, 16));
    assert_eq!(Some(0x00ff00), pixel_at(&canvas, 15, 23));
    assert_eq!(Some(palette.background), pixel_at(&canvas, 0, 24));
}

#[test]
fn media_frame_accepts_fractional_display_size_from_svg_viewbox() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(360, 560, palette.background);
    let image: UiNode = ImageSurface::from_rgba(
        "media",
        "fingerprint",
        650,
        1049,
        [0, 255, 0, 255].repeat(650 * 1049),
    )
    .kuc_expect("valid image surface")
    .content_scale(200)
    .display_size_exact(324.9855, 524.3)
    .into();
    let root = image.visual_role(UiVisualRole::MediaFrame);

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 360,
            height: 560,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(0x00ff00), pixel_at(&canvas, 17, 0));
    assert_eq!(Some(0x00ff00), pixel_at(&canvas, 341, 523));
    assert_eq!(Some(palette.background), pixel_at(&canvas, 342, 523));
}

#[path = "ui_tree_canvas_image_media_frame_tests/frame_image_media.rs"]
mod frame_image_media;
