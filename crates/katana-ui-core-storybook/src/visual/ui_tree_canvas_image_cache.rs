use super::canvas::Canvas;

use super::ui_tree_canvas_image_cache_entry::CachedImageSurface;

use super::ui_tree_canvas_image_cache_key::CachedImageKey;

use super::ui_tree_canvas_image_raster_cache::rasterize_cached_surface;

use super::ui_tree_canvas_types::{RgbaBlitRequest, RgbaSourceRect};

use katana_ui_core::render_model::UiImageSurfaceProps;

use std::cell::RefCell;

#[path = "ui_tree_canvas_image_cache_spans.rs"]
mod spans;

use spans::{blit_opaque_spans, blit_translucent_spans};

const MAX_CACHE_ENTRIES: usize = 24;

thread_local! {
    static IMAGE_CACHE: RefCell<Vec<CachedImageSurface>> = const { RefCell::new(Vec::new()) };
}

#[derive(Clone, Copy)]
struct CachedBlitTarget {
    left: usize,
    top: usize,
    width: usize,
    height: usize,
}

impl CachedBlitTarget {
    fn from_request(
        canvas: &Canvas,
        request: RgbaBlitRequest<'_>,
        cached: &CachedImageSurface,
    ) -> Self {
        let left = canvas.to_physical_x(request.area.x);
        let right = canvas.to_physical_x(request.area.x.saturating_add(request.area.width));
        let top = canvas.to_physical_y(request.area.y);
        let bottom = canvas.to_physical_y(request.area.y.saturating_add(request.area.height));
        Self {
            left,
            top,
            width: right.saturating_sub(left).min(cached.width),
            height: bottom.saturating_sub(top).min(cached.height),
        }
    }

    fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }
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
    blit_opaque_spans(
        canvas,
        cached,
        cache_y,
        row_start_x,
        row_end_x,
        dest_left,
        dest_y,
    );
    blit_translucent_spans(
        canvas,
        cached,
        cache_y,
        row_start_x,
        row_end_x,
        dest_left,
        dest_y,
    );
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

fn cached_source_y(source: RgbaSourceRect, source_height: u32, target_height: usize) -> usize {
    if source.y <= 0.0 || source.height <= 0.0 {
        return 0;
    }
    (source.y * target_height as f32 / source_height.max(1) as f32)
        .round()
        .max(0.0) as usize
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
#[path = "ui_tree_canvas_image_cache/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_image_cache/blit_cached_canvas.rs"]
mod blit_cached_canvas;
pub(super) use blit_cached_canvas::try_blit_cached_image;

#[cfg(test)]
use blit_cached_canvas::{blit_cached_canvas, blit_cached_canvas_unclipped};
