use super::*;

#[test]
fn cached_image_key_accepts_retina_canvas_scale() {
    let image = image_surface(8, 4);

    let key = CachedImageKey::new(&image, 2.0, 16, 8);

    assert!(key.is_some());
}

#[test]
fn cached_image_key_rejects_fractional_reference_scale() {
    let image = image_surface(8, 4);

    let key = CachedImageKey::new(&image, 1.85, 16, 8);

    assert!(key.is_none());
}

#[test]
fn cached_image_surface_uses_physical_retina_extent() {
    let image = image_surface(8, 4);

    let cached = rasterize_cached_surface(&image, 16, 8, 2.0);

    assert_eq!(32, cached.width);
    assert_eq!(16, cached.height);
}

#[test]
fn cached_retina_blit_matches_direct_retina_blit() {
    let image = image_surface(32, 16);
    let request = RgbaBlitRequest {
        rgba: &image.rgba,
        width: image.width,
        height: image.height,
        source: RgbaSourceRect::full(image.width, image.height),
        area: UiTreeRenderArea {
            x: 2,
            y: 3,
            width: 16,
            height: 8,
            scroll_y: 0.0,
        },
    };
    let mut direct = Canvas::new_scaled(40, 24, 2.0, 0);
    direct.blit_rgba(request);

    let mut cached = Canvas::new_scaled(40, 24, 2.0, 0);
    assert!(try_blit_cached_image(&mut cached, &image, request, 16, 8));

    assert_eq!(direct.pixels(), cached.pixels());
}

#[test]
fn cached_retina_blit_matches_direct_for_translucent_svg_edges() {
    let image = translucent_edge_surface(32, 16);
    let request = RgbaBlitRequest {
        rgba: &image.rgba,
        width: image.width,
        height: image.height,
        source: RgbaSourceRect::full(image.width, image.height),
        area: UiTreeRenderArea {
            x: 2,
            y: 3,
            width: 16,
            height: 8,
            scroll_y: 0.0,
        },
    };
    let background = 0x1e1e1e;
    let mut direct = Canvas::new_scaled(40, 24, 2.0, background);
    direct.blit_rgba(request);

    let mut cached = Canvas::new_scaled(40, 24, 2.0, background);
    assert!(try_blit_cached_image(&mut cached, &image, request, 16, 8));

    assert_eq!(direct.pixels(), cached.pixels());
}

#[test]
fn cached_retina_blit_falls_back_to_direct_when_bottom_clipped_by_viewport() {
    let image = image_surface(2048, 329);
    let full_target_height = 202usize;
    let visible_height = 112usize;
    let visible_source_height =
        visible_height as f32 * image.height as f32 / full_target_height as f32;
    let request = RgbaBlitRequest {
        rgba: &image.rgba,
        width: image.width,
        height: image.height,
        source: RgbaSourceRect {
            x: 0.0,
            y: 0.0,
            width: image.width as f32,
            height: visible_source_height,
        },
        area: UiTreeRenderArea {
            x: 250,
            y: 2_288,
            width: 1_256,
            height: 112,
            scroll_y: 0.0,
        },
    };
    let mut direct = Canvas::new_scaled(1_280, 2_400, 2.0, 0);
    direct.blit_rgba(request);

    let mut cached = Canvas::new_scaled(1_280, 2_400, 2.0, 0);
    assert!(!try_blit_cached_image(
        &mut cached,
        &image,
        request,
        1_256,
        full_target_height
    ));
    cached.blit_rgba(request);

    assert_eq!(
        first_pixel_diff(direct.pixels(), cached.pixels()),
        None,
        "cached bottom-clipped blit must match direct blit"
    );
}

pub(super) fn image_surface(width: u32, height: u32) -> UiImageSurfaceProps {
    let mut rgba = Vec::new();
    for y in 0..height {
        for x in 0..width {
            rgba.push((x * RED_STEP) as u8);
            rgba.push((y * GREEN_STEP) as u8);
            rgba.push(BLUE_VALUE);
            rgba.push(u8::MAX);
        }
    }
    UiImageSurfaceProps::new("test-image", width, height, rgba)
        .kuc_expect("test image surface should be valid")
        .content_scale(RETINA_CONTENT_SCALE_PERCENT)
}

pub(super) fn first_pixel_diff(left: &[u32], right: &[u32]) -> Option<(usize, u32, u32)> {
    left.iter()
        .zip(right.iter())
        .enumerate()
        .find_map(|(index, (left, right))| (left != right).then_some((index, *left, *right)))
        .or_else(|| {
            (left.len() != right.len()).then_some((
                left.len().min(right.len()),
                left.len() as u32,
                right.len() as u32,
            ))
        })
}
