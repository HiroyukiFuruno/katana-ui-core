use super::super::canvas::Canvas;
use super::super::ui_tree_canvas_image_cache_entry::CachedImageSurface;

pub(super) fn blit_opaque_spans(
    canvas: &mut Canvas,
    cached: &CachedImageSurface,
    cache_y: usize,
    row_start_x: usize,
    row_end_x: usize,
    dest_left: usize,
    dest_y: usize,
) {
    let cache_row = cache_y.saturating_mul(cached.width);
    for &(span_start_x, span_end_x) in cached.opaque_spans.get(cache_y).into_iter().flatten() {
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
        canvas.pixels[dest_start..dest_end]
            .copy_from_slice(&cached.pixels[cache_start..cache_start + copy_width]);
    }
}

pub(super) fn blit_translucent_spans(
    canvas: &mut Canvas,
    cached: &CachedImageSurface,
    cache_y: usize,
    row_start_x: usize,
    row_end_x: usize,
    dest_left: usize,
    dest_y: usize,
) {
    let Some(spans) = cached.translucent_spans.get(cache_y) else {
        return;
    };
    let cache_row = cache_y.saturating_mul(cached.width);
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
            canvas.pixels[dest_index] = super::super::canvas_color::blend_color(
                canvas.pixels[dest_index],
                cached.pixels[source_index],
                cached.alpha[source_index],
            );
        }
    }
}
