use super::{
    CachedImageKey, CachedImageSurface, Canvas, RgbaBlitRequest, UiImageSurfaceProps,
    blit_cached_spans, blit_cached_surface, cached_draw_rect, can_use_cached_request, coordinates,
    rasterize_cached_surface, remember_cached_canvas,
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
    let left = canvas.to_physical_x(request.area.x);
    let right = canvas.to_physical_x(request.area.x.saturating_add(request.area.width));
    let top = canvas.to_physical_y(request.area.y);
    let bottom = canvas.to_physical_y(request.area.y.saturating_add(request.area.height));
    let target_width = right.saturating_sub(left).min(cached.width);
    let target_height = bottom.saturating_sub(top).min(cached.height);
    if target_width == 0 || target_height == 0 {
        return;
    }
    let source_y = coordinates::cached_source_y(request.source, source_height, cached.height);
    if canvas.clip.is_none() {
        blit_cached_canvas_unclipped(
            canvas,
            cached,
            left,
            top,
            target_width,
            target_height,
            source_y,
        );
        return;
    }
    blit_cached_canvas_clipped(
        canvas,
        cached,
        left,
        top,
        target_width,
        target_height,
        source_y,
    );
}

pub(super) fn blit_cached_canvas_clipped(
    canvas: &mut Canvas,
    cached: &CachedImageSurface,
    left: usize,
    top: usize,
    target_width: usize,
    target_height: usize,
    source_y: usize,
) {
    let (draw_left, draw_top, draw_width, draw_height) =
        cached_draw_rect(canvas, left, top, target_width, target_height);
    if draw_width == 0 || draw_height == 0 {
        return;
    }
    let source_x = draw_left.saturating_sub(left);
    let source_y = source_y.saturating_add(draw_top.saturating_sub(top));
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
    left: usize,
    top: usize,
    target_width: usize,
    target_height: usize,
    source_y: usize,
) {
    for y in 0..target_height {
        let cache_y = source_y.saturating_add(y);
        if cache_y >= cached.height {
            break;
        }
        let cache_row = cache_y.saturating_mul(cached.width);
        if cached.alpha[cache_row..cache_row + target_width]
            .iter()
            .all(|alpha| *alpha == u8::MAX)
        {
            let dest_y = top.saturating_add(y);
            if dest_y >= canvas.height {
                break;
            }
            let dest_start = dest_y.saturating_mul(canvas.width).saturating_add(left);
            let dest_end = dest_start
                .saturating_add(target_width)
                .min(canvas.pixels.len());
            let copy_width = dest_end.saturating_sub(dest_start);
            canvas.pixels[dest_start..dest_end]
                .copy_from_slice(&cached.pixels[cache_row..cache_row + copy_width]);
            continue;
        }
        let dest_y = top.saturating_add(y);
        if dest_y >= canvas.height {
            break;
        }
        blit_cached_spans(canvas, cached, cache_y, 0, target_width, left, dest_y);
    }
}
