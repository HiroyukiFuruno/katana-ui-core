use super::*;

#[test]
fn cache_hit_and_capacity_eviction_use_the_latest_surfaces() {
    clear_cache();
    let first = image_surface("cache-0", u8::MAX);
    let first_key = CachedImageKey::new(&first, 1.0, 2, 2).kuc_expect("cache key should be valid");
    let mut canvas = Canvas::new(4, 4, 0);
    assert!(try_blit_cached_image(
        &mut canvas,
        &first,
        request(&first, 0, 0, 2, 2),
        2,
        2,
    ));
    assert!(try_blit_cached_image(
        &mut canvas,
        &first,
        request(&first, 0, 0, 2, 2),
        2,
        2,
    ));

    for index in 1..=MAX_CACHE_ENTRIES {
        let image = image_surface(&format!("cache-{index}"), u8::MAX);
        assert!(try_blit_cached_image(
            &mut canvas,
            &image,
            request(&image, 0, 0, 2, 2),
            2,
            2,
        ));
    }

    IMAGE_CACHE.with(|cache| {
        let cache = cache.borrow();
        assert_eq!(MAX_CACHE_ENTRIES, cache.len());
        assert!(cache.iter().all(|entry| entry.key != first_key));
    });
    clear_cache();
}

#[test]
fn cached_canvas_handles_empty_clipped_and_out_of_range_draws() {
    let opaque_image = image_surface("opaque", u8::MAX);
    let opaque = rasterize_cached_surface(&opaque_image, 2, 2, 1.0);
    let mut canvas = Canvas::new(2, 2, 0);
    draw_empty_cached_canvas(&mut canvas, &opaque_image, &opaque);
    draw_clipped_cached_canvas(&mut canvas, &opaque_image, &opaque);
    draw_out_of_range_cached_canvases(&mut canvas, &opaque_image, &opaque);
}

pub(super) fn draw_empty_cached_canvas(
    canvas: &mut Canvas,
    image: &UiImageSurfaceProps,
    cached: &CachedImageSurface,
) {
    blit_cached_canvas(canvas, cached, request(image, 0, 0, 0, 2), image.height, 2);
}

pub(super) fn draw_clipped_cached_canvas(
    canvas: &mut Canvas,
    image: &UiImageSurfaceProps,
    cached: &CachedImageSurface,
) {
    canvas.clip = Some(CanvasClip {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    });
    blit_cached_canvas(canvas, cached, request(image, 1, 1, 1, 1), image.height, 2);
    let mut clipped_source_outside = request(image, 0, 0, 1, 1);
    clipped_source_outside.source.y = 10.0;
    clipped_source_outside.source.height = 1.0;
    blit_cached_canvas(canvas, cached, clipped_source_outside, image.height, 2);
}

pub(super) fn draw_out_of_range_cached_canvases(
    canvas: &mut Canvas,
    opaque_image: &UiImageSurfaceProps,
    opaque: &CachedImageSurface,
) {
    canvas.clip = None;
    let mut source_outside = request(opaque_image, 0, 0, 1, 1);
    source_outside.source.y = 10.0;
    source_outside.source.height = 1.0;
    blit_cached_canvas(canvas, opaque, source_outside, opaque_image.height, 2);
    blit_cached_canvas(
        canvas,
        opaque,
        request(opaque_image, 0, 3, 1, 1),
        opaque_image.height,
        2,
    );

    let translucent_image = image_surface("translucent", 128);
    let translucent = rasterize_cached_surface(&translucent_image, 2, 2, 1.0);
    blit_cached_canvas(
        canvas,
        &translucent,
        request(&translucent_image, 0, 3, 1, 1),
        translucent_image.height,
        2,
    );
}

#[test]
fn cached_span_guards_reject_empty_and_malformed_ranges() {
    let image = image_surface("spans", 128);
    let mut cached = rasterize_cached_surface(&image, 2, 2, 1.0);
    let mut canvas = Canvas::new(2, 2, 0);

    blit_cached_spans(&mut canvas, &cached, 0, 0, 1, 0, 3);
    blit_cached_spans(&mut canvas, &cached, 0, 1, 1, 0, 0);

    cached.opaque_spans = vec![vec![(1, 1), (5, 6)]];
    cached.translucent_spans = vec![vec![(1, 1), (5, 6)]];
    blit_cached_spans(&mut canvas, &cached, 0, 0, 10, 0, 0);

    cached.translucent_spans.clear();
    blit_cached_spans(&mut canvas, &cached, 0, 0, 1, 0, 0);

    cached.opaque_spans = vec![vec![(0, 1)]];
    blit_cached_spans(&mut canvas, &cached, 0, 0, 1, 0, 0);
    assert_eq!(cached.pixels[0], canvas.pixels()[0]);
}

#[test]
fn cached_source_offset_scales_positive_source_coordinates() {
    assert_eq!(
        4,
        cached_source_y(
            RgbaSourceRect {
                x: 0.0,
                y: 2.0,
                width: 2.0,
                height: 1.0,
            },
            4,
            8,
        )
    );
}

pub(super) fn clear_cache() {
    IMAGE_CACHE.with(|cache| cache.borrow_mut().clear());
}

pub(super) fn image_surface(fingerprint: &str, alpha: u8) -> UiImageSurfaceProps {
    UiImageSurfaceProps::new(fingerprint, 2, 2, [64, 128, 192, alpha].repeat(4))
        .kuc_expect("test image should be valid")
}
