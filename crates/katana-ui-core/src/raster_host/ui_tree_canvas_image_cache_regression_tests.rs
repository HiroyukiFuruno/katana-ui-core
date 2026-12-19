use super::canvas::Canvas;

use super::ui_tree_canvas_image_cache::try_blit_cached_image;

use super::ui_tree_canvas_image_cache_key::CachedImageKey;

use super::ui_tree_canvas_image_raster_cache::rasterize_cached_surface;

use super::{RgbaBlitRequest, RgbaSourceRect, UiTreeRenderArea};

use crate::test_assert::KucTestExpect;

use katana_ui_core::render_model::UiImageSurfaceProps;

const RED_STEP: u32 = 8;

const GREEN_STEP: u32 = 16;

const BLUE_VALUE: u8 = 128;

const RETINA_CONTENT_SCALE_PERCENT: u32 = 200;

const TRANSLUCENT_EDGE_OUTER_ALPHA: u8 = 48;

const TRANSLUCENT_EDGE_INNER_ALPHA: u8 = 128;

const TRANSLUCENT_EDGE_COLOR: u8 = 220;

#[test]
fn clipped_cached_translucent_surface_uses_span_blending_inside_the_clip() {
    let mut image = translucent_edge_surface(8, 4);
    image.fingerprint = "clipped-translucent-cache".to_string();
    let request = RgbaBlitRequest {
        rgba: &image.rgba,
        width: image.width,
        height: image.height,
        source: RgbaSourceRect::full(image.width, image.height),
        area: UiTreeRenderArea {
            x: 1,
            y: 1,
            width: 4,
            height: 2,
            scroll_y: 0.0,
        },
    };
    let mut warm = Canvas::new_scaled(6, 4, 2.0, 0x1e1e1e);
    assert!(try_blit_cached_image(&mut warm, &image, request, 4, 2));

    let mut clipped = Canvas::new_scaled(6, 4, 2.0, 0x1e1e1e);
    clipped.with_clip(2, 1, 2, 2, &mut |canvas| {
        assert!(try_blit_cached_image(canvas, &image, request, 4, 2));
    });

    assert_ne!(0x1e1e1e, clipped.pixels()[2 * clipped.width() + 4]);
}

fn translucent_edge_surface(width: u32, height: u32) -> UiImageSurfaceProps {
    let mut rgba = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let edge_distance = x
                .min(y)
                .min(width.saturating_sub(1).saturating_sub(x))
                .min(height.saturating_sub(1).saturating_sub(y));
            let alpha = match edge_distance {
                0 => TRANSLUCENT_EDGE_OUTER_ALPHA,
                1 => TRANSLUCENT_EDGE_INNER_ALPHA,
                _ => u8::MAX,
            };
            rgba.push(TRANSLUCENT_EDGE_COLOR);
            rgba.push(TRANSLUCENT_EDGE_COLOR);
            rgba.push(TRANSLUCENT_EDGE_COLOR);
            rgba.push(alpha);
        }
    }
    UiImageSurfaceProps::new("translucent-edge", width, height, rgba)
        .kuc_expect("test image surface should be valid")
        .content_scale(RETINA_CONTENT_SCALE_PERCENT)
}

#[path = "ui_tree_canvas_image_cache_regression_tests/cached_retina_image.rs"]
mod cached_retina_image;
