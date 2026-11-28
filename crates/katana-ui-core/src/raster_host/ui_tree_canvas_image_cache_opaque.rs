use super::super::canvas::Canvas;
use super::super::ui_tree_canvas_image_cache_entry::CachedImageSurface;

pub(super) fn blit_opaque_spans(
    canvas: &mut Canvas,
    cached: &CachedImageSurface,
    cache_y: usize,
    cache_row: usize,
    row_start_x: usize,
    row_end_x: usize,
    dest_left: usize,
    dest_y: usize,
) {
    for &(start, end) in cached.opaque_spans.get(cache_y).into_iter().flatten() {
        let start = start.max(row_start_x);
        let end = end.min(row_end_x);
        if start >= end {
            continue;
        }
        let cache_start = cache_row.saturating_add(start);
        let cache_end = cache_row.saturating_add(end).min(cached.pixels.len());
        if cache_start >= cache_end {
            continue;
        }
        let dest_x = dest_left.saturating_add(start.saturating_sub(row_start_x));
        let dest_start = dest_y.saturating_mul(canvas.width).saturating_add(dest_x);
        let dest_end = dest_start
            .saturating_add(cache_end.saturating_sub(cache_start))
            .min(canvas.pixels.len());
        let copy_width = dest_end.saturating_sub(dest_start);
        canvas.pixels[dest_start..dest_end]
            .copy_from_slice(&cached.pixels[cache_start..cache_start + copy_width]);
    }
}
