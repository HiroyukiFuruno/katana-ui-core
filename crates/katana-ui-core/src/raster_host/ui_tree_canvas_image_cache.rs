use super::canvas::Canvas;

use super::ui_tree_canvas_image_cache_entry::CachedImageSurface;

use super::ui_tree_canvas_image_cache_key::CachedImageKey;

use super::ui_tree_canvas_image_raster_cache::rasterize_cached_surface;

use super::ui_tree_canvas_types::RgbaBlitRequest;

use katana_ui_core::render_model::UiImageSurfaceProps;

use std::cell::RefCell;

const MAX_CACHE_ENTRIES: usize = 24;

#[path = "ui_tree_canvas_image_cache_coordinates.rs"]
mod coordinates;

#[path = "ui_tree_canvas_image_cache_opaque.rs"]
mod opaque;

thread_local! {
    static IMAGE_CACHE: RefCell<Vec<CachedImageSurface>> = const { RefCell::new(Vec::new()) };
}

fn cached_draw_rect(
    canvas: &Canvas,
    left: usize,
    top: usize,
    target_width: usize,
    target_height: usize,
) -> (usize, usize, usize, usize) {
    let mut draw_left = left;
    let mut draw_top = top;
    let mut draw_right = left.saturating_add(target_width).min(canvas.width);
    let mut draw_bottom = top.saturating_add(target_height).min(canvas.height);
    if let Some(clip) = canvas.clip {
        draw_left = draw_left.max(clip.x);
        draw_top = draw_top.max(clip.y);
        draw_right = draw_right.min(clip.right());
        draw_bottom = draw_bottom.min(clip.bottom());
    }
    (
        draw_left,
        draw_top,
        draw_right.saturating_sub(draw_left),
        draw_bottom.saturating_sub(draw_top),
    )
}

fn blit_cached_spans(
    canvas: &mut Canvas,
    cached: &CachedImageSurface,
    cache_y: usize,
    row_start_x: usize,
    row_end_x: usize,
    dest_left: usize,
    dest_y: usize,
) {
    if dest_y >= canvas.height || row_start_x >= row_end_x {
        return;
    }
    let cache_row = cache_y.saturating_mul(cached.width);
    opaque::blit_opaque_spans(
        canvas,
        cached,
        cache_y,
        cache_row,
        row_start_x,
        row_end_x,
        dest_left,
        dest_y,
    );
    let Some(spans) = cached.translucent_spans.get(cache_y) else {
        return;
    };
    for &(span_start_x, span_end_x) in spans {
        let span_start_x = span_start_x.max(row_start_x);
        let span_end_x = span_end_x.min(row_end_x);
        if span_start_x >= span_end_x {
            continue;
        }
        let cache_start = cache_row.saturating_add(span_start_x);
        let cache_end = cache_row
            .saturating_add(span_end_x)
            .min(cached.pixels.len());
        if cache_start >= cache_end {
            continue;
        }
        let dest_x = dest_left.saturating_add(span_start_x.saturating_sub(row_start_x));
        let dest_start = dest_y.saturating_mul(canvas.width).saturating_add(dest_x);
        let dest_end = dest_start
            .saturating_add(cache_end.saturating_sub(cache_start))
            .min(canvas.pixels.len());
        let copy_width = dest_end.saturating_sub(dest_start);
        for index in 0..copy_width {
            let source_index = cache_start.saturating_add(index);
            let dest_index = dest_start.saturating_add(index);
            canvas.pixels[dest_index] = super::canvas_color::blend_color(
                canvas.pixels[dest_index],
                cached.pixels[source_index],
                cached.alpha[source_index],
            );
        }
    }
}

fn blit_cached_surface(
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

fn remember_cached_canvas(key: CachedImageKey, surface: CachedImageSurface) {
    IMAGE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.retain(|entry| entry.key != key);
        cache.push(CachedImageSurface { key, ..surface });
        while cache.len() > MAX_CACHE_ENTRIES {
            cache.remove(0);
        }
    });
}

fn can_use_cached_request(
    request: &RgbaBlitRequest<'_>,
    image: &UiImageSurfaceProps,
    target_width: usize,
) -> bool {
    request.source.x.abs() < f32::EPSILON
        && (request.source.width - image.width as f32).abs() < 1.0
        && request.source.y.abs() < f32::EPSILON
        && (request.source.height - image.height as f32).abs() < 1.0
        && request.area.width <= target_width
}

#[cfg(test)]
#[path = "ui_tree_canvas_image_cache/ui_tree_canvas_image_cache_tests.rs"]
mod tests;

#[path = "ui_tree_canvas_image_cache/blit_cached_canvas.rs"]
mod blit_cached_canvas;
use blit_cached_canvas::blit_cached_canvas;
#[cfg(test)]
use blit_cached_canvas::blit_cached_canvas_unclipped;
pub(super) use blit_cached_canvas::try_blit_cached_image;
