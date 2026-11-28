use super::canvas_scale::physical_size;
use super::ui_tree_canvas_image_cache_entry::CachedImageSurface;
use super::ui_tree_canvas_image_cache_key::CachedImageKey;
use super::ui_tree_canvas_rgba::{packed_rgb, rgba_alpha, rgba_sample};
use super::ui_tree_canvas_types::{RgbaBlitRequest, RgbaSourceRect};
use katana_ui_core::render_model::UiImageSurfaceProps;

pub(super) fn rasterize_cached_surface(
    image: &UiImageSurfaceProps,
    target_width: usize,
    target_height: usize,
    canvas_scale: f32,
) -> CachedImageSurface {
    let physical_width = physical_size(target_width, canvas_scale).max(1);
    let physical_height = physical_size(target_height, canvas_scale).max(1);
    let mut cached = CachedRasterRows::new(physical_width, physical_height);
    let request = RgbaBlitRequest {
        rgba: &image.rgba,
        width: image.width,
        height: image.height,
        source: RgbaSourceRect::full(image.width, image.height),
        area: super::ui_tree_canvas_types::UiTreeRenderArea {
            x: 0,
            y: 0,
            width: target_width,
            height: target_height,
            scroll_y: 0.0,
        },
    };
    for y in 0..physical_height {
        rasterize_cached_row(&request, y, physical_width, physical_height, &mut cached);
    }
    cached.into_surface(physical_width, physical_height)
}

struct CachedRasterRows {
    pixels: Vec<u32>,
    alpha: Vec<u8>,
    opaque_rows: Vec<bool>,
    opaque_spans: Vec<Vec<(usize, usize)>>,
    translucent_spans: Vec<Vec<(usize, usize)>>,
}

impl CachedRasterRows {
    fn new(width: usize, height: usize) -> Self {
        let pixel_count = width * height;
        Self {
            pixels: vec![0; pixel_count],
            alpha: vec![0; pixel_count],
            opaque_rows: vec![true; height],
            opaque_spans: vec![Vec::new(); height],
            translucent_spans: vec![Vec::new(); height],
        }
    }

    fn into_surface(self, width: usize, height: usize) -> CachedImageSurface {
        CachedImageSurface {
            key: CachedImageKey::placeholder(),
            width,
            height,
            pixels: self.pixels,
            alpha: self.alpha,
            opaque_rows: self.opaque_rows,
            opaque_spans: self.opaque_spans,
            translucent_spans: self.translucent_spans,
        }
    }
}

fn rasterize_cached_row(
    request: &RgbaBlitRequest<'_>,
    y: usize,
    physical_width: usize,
    physical_height: usize,
    cached: &mut CachedRasterRows,
) {
    let source_y = sample_position(y, request.height as f32, physical_height);
    let mut opaque_span_start = None;
    let mut translucent_span_start = None;
    for x in 0..physical_width {
        let source_x = sample_position(x, request.width as f32, physical_width);
        let sample = rgba_sample(request, source_x, source_y);
        let sample_alpha = rgba_alpha(sample);
        let offset = y * physical_width + x;
        cached.pixels[offset] = packed_rgb(sample);
        cached.alpha[offset] = sample_alpha;
        cached.opaque_rows[y] &= sample_alpha == u8::MAX;
        update_cached_spans(
            cached,
            y,
            x,
            sample_alpha,
            &mut opaque_span_start,
            &mut translucent_span_start,
        );
    }
    close_cached_spans(
        cached,
        y,
        physical_width,
        opaque_span_start,
        translucent_span_start,
    );
}

fn update_cached_spans(
    cached: &mut CachedRasterRows,
    y: usize,
    x: usize,
    alpha: u8,
    opaque_start: &mut Option<usize>,
    translucent_start: &mut Option<usize>,
) {
    match alpha {
        0 => {
            close_span(&mut cached.opaque_spans[y], opaque_start, x);
            close_span(&mut cached.translucent_spans[y], translucent_start, x);
        }
        u8::MAX => {
            close_span(&mut cached.translucent_spans[y], translucent_start, x);
            opaque_start.get_or_insert(x);
        }
        _ => {
            close_span(&mut cached.opaque_spans[y], opaque_start, x);
            translucent_start.get_or_insert(x);
        }
    }
}

fn close_cached_spans(
    cached: &mut CachedRasterRows,
    y: usize,
    width: usize,
    opaque_start: Option<usize>,
    translucent_start: Option<usize>,
) {
    if let Some(start) = opaque_start {
        cached.opaque_spans[y].push((start, width));
    }
    if let Some(start) = translucent_start {
        cached.translucent_spans[y].push((start, width));
    }
}

fn close_span(spans: &mut Vec<(usize, usize)>, start: &mut Option<usize>, end: usize) {
    if let Some(start) = start.take() {
        spans.push((start, end));
    }
}

fn sample_position(target_index: usize, source_extent: f32, target_extent: usize) -> f32 {
    const PIXEL_CENTER_OFFSET: f32 = 0.5;
    ((target_index as f32 + PIXEL_CENTER_OFFSET) * source_extent / target_extent.max(1) as f32
        - PIXEL_CENTER_OFFSET)
        .max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_assert::KucTestExpect;

    #[test]
    fn transparent_pixel_closes_opaque_and_translucent_spans() {
        let image = UiImageSurfaceProps::new(
            "mixed-alpha",
            3,
            1,
            vec![255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0],
        )
        .kuc_expect("valid mixed-alpha image");

        let cached = rasterize_cached_surface(&image, 3, 1, 1.0);

        assert_eq!(vec![(0, 1)], cached.opaque_spans[0]);
        assert_eq!(vec![(1, 2)], cached.translucent_spans[0]);
        assert!(!cached.opaque_rows[0]);

        let opaque_then_transparent =
            UiImageSurfaceProps::new("opaque-gap", 2, 1, vec![255, 0, 0, 255, 0, 0, 0, 0])
                .kuc_expect("valid opaque-gap image");
        let cached = rasterize_cached_surface(&opaque_then_transparent, 2, 1, 1.0);
        assert_eq!(vec![(0, 1)], cached.opaque_spans[0]);
    }
}
