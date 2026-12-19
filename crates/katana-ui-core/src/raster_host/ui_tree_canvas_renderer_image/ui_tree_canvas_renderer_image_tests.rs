use super::*;
use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;
use crate::test_assert::KucTestExpect;
use katana_ui_core::render_model::{
    UiDimension, UiImageSurfaceProps, UiImageSurfaceTransform, UiNodeKind,
};
use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn image_geometry_helpers_cover_negative_scroll_and_scale_boundaries() {
    assert_eq!(0, scrolled_text_y(-1));
    assert_eq!(8, raster_scaled_extent(8, 2.0, 1.0, false));
    assert_eq!(1.0, normalized_scale_factor(f32::NAN));
}

#[test]
fn image_renderer_preserves_media_frame_selection_and_export_offsets() {
    let (image, renderer, palette, area) = image_render_fixture();
    assert_standard_image_render(&renderer, palette, area, &image);
    assert_media_and_export_image_render(&renderer, palette, area, &image);
    assert_image_geometry_helpers();
}

fn image_render_fixture() -> (
    UiImageSurfaceProps,
    UiTreeCanvasRenderer,
    UiTreeCanvasPalette,
    UiTreeRenderArea,
) {
    let image =
        UiImageSurfaceProps::new("image", SOURCE_WIDTH, SOURCE_HEIGHT, vec![0xaa; 8 * 4 * 4])
            .kuc_expect("test image must be valid")
            .content_scale(RETINA_SCALE)
            .display_size(SOURCE_HEIGHT, 2)
            .selection_text("image text")
            .transform(UiImageSurfaceTransform::new(ZOOM_PERCENT, -1, 1));
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::new(theme);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: CANVAS_EDGE,
        height: CANVAS_EDGE,
        scroll_y: 1.0,
    };
    (image, renderer, palette, area)
}

fn assert_standard_image_render(
    renderer: &UiTreeCanvasRenderer,
    palette: UiTreeCanvasPalette,
    area: UiTreeRenderArea,
    image: &UiImageSurfaceProps,
) {
    let standard = UiNode::new(UiNodeKind::ImageSurface, "")
        .image_surface(image.clone())
        .selectable(true);
    let mut standard_canvas = Canvas::new(CANVAS_EDGE, CANVAS_EDGE, palette.background);
    let mut standard_y = 0;
    renderer.draw_image(
        &mut standard_canvas,
        &standard,
        0,
        &mut standard_y,
        area,
        palette,
    );
    assert!(standard_y > 0);
    assert!(
        standard_canvas
            .text_runs()
            .iter()
            .any(|run| run.text() == "image text")
    );
}

fn assert_media_and_export_image_render(
    renderer: &UiTreeCanvasRenderer,
    palette: UiTreeCanvasPalette,
    area: UiTreeRenderArea,
    image: &UiImageSurfaceProps,
) {
    let media = UiNode::new(UiNodeKind::ImageSurface, "")
        .image_surface(image.clone())
        .visual_role(UiVisualRole::MediaFrame)
        .height(UiDimension::Px(LINE_HEIGHT));
    let mut media_canvas = Canvas::new_scaled_with_raster_scale(
        CANVAS_EDGE,
        CANVAS_EDGE,
        1.0,
        2.0,
        palette.background,
    )
    .with_reference_capture_image_surface_extents();
    let mut media_y = 0;
    renderer.draw_image(&mut media_canvas, &media, 0, &mut media_y, area, palette);
    assert_eq!(12, media_y);

    let export = UiNode::new(UiNodeKind::ImageSurface, "")
        .image_surface(image.clone())
        .visual_role(UiVisualRole::ExportMediaFrame)
        .height(UiDimension::Px(LINE_HEIGHT));
    let mut export_canvas = Canvas::new(CANVAS_EDGE, EXPORT_HEIGHT, palette.background);
    let mut export_y = 0;
    renderer.draw_image(&mut export_canvas, &export, 0, &mut export_y, area, palette);
    assert_eq!(12, export_y);
}

fn assert_image_geometry_helpers() {
    assert_eq!(5, image_container_height(0, 5, false));
    assert_eq!(7, image_container_height(7, 5, true));
    assert_eq!(7, image_container_height(7, 5, false));
    assert_eq!(4, scrolled_text_y(4));
    assert_eq!(6, raster_scaled_extent(3, 1.0, 2.0, false));
    assert_eq!(2.0, normalized_scale_factor(2.0));
}

const SOURCE_WIDTH: u32 = 8;
const SOURCE_HEIGHT: u32 = 4;
const RETINA_SCALE: u32 = 200;
const ZOOM_PERCENT: u32 = 125;
const CANVAS_EDGE: usize = 24;
const LINE_HEIGHT: u16 = 12;
const EXPORT_HEIGHT: usize = 32;
