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

pub(super) fn try_blit_cached_image(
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

fn blit_cached_canvas(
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

fn blit_clipped_cached_canvas(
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

fn blit_cached_canvas_unclipped(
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
mod tests {
    use super::super::canvas_clip::CanvasClip;
    use super::super::ui_tree_canvas_types::UiTreeRenderArea;
    use super::*;
    use crate::test_assert::KucTestExpect;

    #[test]
    fn cache_hit_and_capacity_eviction_use_the_latest_surfaces() {
        clear_cache();
        let first = image_surface("cache-0", u8::MAX);
        let first_key =
            CachedImageKey::new(&first, 1.0, 2, 2).kuc_expect("cache key should be valid");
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

    fn draw_empty_cached_canvas(
        canvas: &mut Canvas,
        image: &UiImageSurfaceProps,
        cached: &CachedImageSurface,
    ) {
        blit_cached_canvas(canvas, cached, request(image, 0, 0, 0, 2), image.height, 2);
    }

    fn draw_clipped_cached_canvas(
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

    fn draw_out_of_range_cached_canvases(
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

    fn clear_cache() {
        IMAGE_CACHE.with(|cache| cache.borrow_mut().clear());
    }

    fn image_surface(fingerprint: &str, alpha: u8) -> UiImageSurfaceProps {
        UiImageSurfaceProps::new(fingerprint, 2, 2, [64, 128, 192, alpha].repeat(4))
            .kuc_expect("test image should be valid")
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
}
