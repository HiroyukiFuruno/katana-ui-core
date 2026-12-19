use super::super::canvas_clip::CanvasClip;

use super::super::ui_tree_canvas_types::UiTreeRenderArea;

use super::*;

use crate::test_assert::KucTestExpect;

#[test]
fn unclipped_cached_canvas_stops_before_out_of_bounds_destination_rows() {
    let opaque_image = image_surface("opaque-outside", u8::MAX);
    let opaque = rasterize_cached_surface(&opaque_image, 2, 2, 1.0);
    let mut canvas = Canvas::new(2, 2, 0);
    blit_cached_canvas_unclipped(
        &mut canvas,
        &opaque,
        CachedBlitTarget {
            left: 0,
            top: 3,
            width: 1,
            height: 1,
        },
        0,
    );

    let translucent_image = image_surface("translucent-outside", 128);
    let translucent = rasterize_cached_surface(&translucent_image, 2, 2, 1.0);
    blit_cached_canvas_unclipped(
        &mut canvas,
        &translucent,
        CachedBlitTarget {
            left: 0,
            top: 3,
            width: 1,
            height: 1,
        },
        0,
    );
}

fn request(
    image: &UiImageSurfaceProps,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> RgbaBlitRequest<'_> {
    RgbaBlitRequest {
        rgba: &image.rgba,
        width: image.width,
        height: image.height,
        source: RgbaSourceRect::full(image.width, image.height),
        area: UiTreeRenderArea {
            x,
            y,
            width,
            height,
            scroll_y: 0.0,
        },
    }
}

#[path = "tests/cached_canvas_empty.rs"]
mod cached_canvas_empty;
use cached_canvas_empty::image_surface;
