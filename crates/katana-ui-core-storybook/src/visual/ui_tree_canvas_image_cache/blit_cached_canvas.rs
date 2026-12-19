use super::{
    CachedBlitTarget, CachedImageKey, CachedImageSurface, Canvas, IMAGE_CACHE, RgbaBlitRequest,
    UiImageSurfaceProps, blit_cached_spans, cached_draw_rect, cached_source_y,
    can_use_cached_request, rasterize_cached_surface, remember_cached_canvas,
};

pub(in super::super) fn try_blit_cached_image(
    canvas: &mut Canvas,
    image: &UiImageSurfaceProps,
    request: RgbaBlitRequest<'_>,
    target_width: usize,
    target_height: usize,
) -> bool {
    let Some(key) = CachedImageKey::new(image, canvas.scale_factor(), target_width, target_height)
    else {
        return false;
    };
    if !can_use_cached_request(&request, image, target_width) {
        return false;
    }
    if blit_cached_surface(canvas, &key, request, image.height, target_height) {
        return true;
    }
    let cached =
        rasterize_cached_surface(image, target_width, target_height, canvas.scale_factor());
    blit_cached_canvas(canvas, &cached, request, image.height, target_height);
    remember_cached_canvas(key, cached);
    true
}

pub(super) fn blit_cached_canvas(
    canvas: &mut Canvas,
    cached: &CachedImageSurface,
    request: RgbaBlitRequest<'_>,
    source_height: u32,
    _target_height: usize,
) {
    let target = CachedBlitTarget::from_request(canvas, request, cached);
    if target.is_empty() {
        return;
    }
    let source_y = cached_source_y(request.source, source_height, cached.height);
    if canvas.clip.is_none() {
        blit_cached_canvas_unclipped(canvas, cached, target, source_y);
        return;
    }
    blit_clipped_cached_canvas(canvas, cached, target, source_y);
}

pub(super) fn blit_clipped_cached_canvas(
    canvas: &mut Canvas,
    cached: &CachedImageSurface,
    target: CachedBlitTarget,
    source_y: usize,
) {
    let (draw_left, draw_top, draw_width, draw_height) =
        cached_draw_rect(canvas, target.left, target.top, target.width, target.height);
    if draw_width == 0 || draw_height == 0 {
        return;
    }
    let source_x = draw_left.saturating_sub(target.left);
    let source_y = source_y.saturating_add(draw_top.saturating_sub(target.top));
    for y in 0..draw_height {
        let cache_y = source_y.saturating_add(y);
        if cache_y >= cached.height {
            break;
        }
        let cache_row = cache_y.saturating_mul(cached.width);
        let row_start_x = source_x;
        let row_end_x = source_x.saturating_add(draw_width).min(cached.width);
        let cache_start = cache_row.saturating_add(row_start_x);
        let cache_end = cache_row.saturating_add(row_end_x).min(cached.pixels.len());
        if cache_end > cache_start && cached.row_opaque(cache_y, cache_start, cache_end) {
            let dest_y = draw_top.saturating_add(y);
            let dest_start = dest_y
                .saturating_mul(canvas.width)
                .saturating_add(draw_left);
            let dest_end = dest_start
                .saturating_add(cache_end.saturating_sub(cache_start))
                .min(canvas.pixels.len());
            let copy_width = dest_end.saturating_sub(dest_start);
            canvas.pixels[dest_start..dest_end]
                .copy_from_slice(&cached.pixels[cache_start..cache_start + copy_width]);
            continue;
        }
        blit_cached_spans(
            canvas,
            cached,
            cache_y,
            row_start_x,
            row_end_x,
            draw_left,
            draw_top.saturating_add(y),
        );
    }
}

pub(super) fn blit_cached_canvas_unclipped(
    canvas: &mut Canvas,
    cached: &CachedImageSurface,
    target: CachedBlitTarget,
    source_y: usize,
) {
    for y in 0..target.height {
        let cache_y = source_y.saturating_add(y);
        if cache_y >= cached.height {
            break;
        }
        let cache_row = cache_y.saturating_mul(cached.width);
        if cached.alpha[cache_row..cache_row + target.width]
            .iter()
            .all(|alpha| *alpha == u8::MAX)
        {
            let dest_y = target.top.saturating_add(y);
            if dest_y >= canvas.height {
                break;
            }
            let dest_start = dest_y
                .saturating_mul(canvas.width)
                .saturating_add(target.left);
            let dest_end = dest_start
                .saturating_add(target.width)
                .min(canvas.pixels.len());
            let copy_width = dest_end.saturating_sub(dest_start);
            canvas.pixels[dest_start..dest_end]
                .copy_from_slice(&cached.pixels[cache_row..cache_row + copy_width]);
            continue;
        }
        let dest_y = target.top.saturating_add(y);
        if dest_y >= canvas.height {
            break;
        }
        blit_cached_spans(
            canvas,
            cached,
            cache_y,
            0,
            target.width,
            target.left,
            dest_y,
        );
    }
}

pub(super) fn blit_cached_surface(
    canvas: &mut Canvas,
    key: &CachedImageKey,
    request: RgbaBlitRequest<'_>,
    source_height: u32,
    target_height: usize,
) -> bool {
    IMAGE_CACHE.with(|cache| {
        let cache = cache.borrow();
        let Some(cached) = cache.iter().find(|entry| &entry.key == key) else {
            return false;
        };
        blit_cached_canvas(canvas, cached, request, source_height, target_height);
        true
    })
}
