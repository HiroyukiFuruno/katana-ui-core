use super::canvas_scale::physical_size;
use super::ui_tree_canvas_image_cache_entry::CachedImageSurface;
use super::ui_tree_canvas_image_cache_key::CachedImageKey;
use super::ui_tree_canvas_rgba::{packed_rgb, rgba_alpha, rgba_sample};
use super::ui_tree_canvas_types::{RgbaBlitRequest, RgbaSourceRect};
use katana_ui_core::render_model::UiImageSurfaceProps;

const RGBA_CHANNEL_COUNT: usize = 4;

pub(super) fn rasterize_cached_surface(
    image: &UiImageSurfaceProps,
    target_width: usize,
    target_height: usize,
    canvas_scale: f32,
) -> CachedImageSurface {
    let physical_width = physical_size(target_width, canvas_scale).max(1);
    let physical_height = physical_size(target_height, canvas_scale).max(1);
    let mut rows = CachedRasterRows::new(physical_width, physical_height);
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
        let source_y = sample_position(y, image.height as f32, physical_height);
        rows.rasterize_row(&request, image.width, y, source_y);
    }
    rows.into_surface()
}

struct CachedRasterRows {
    width: usize,
    height: usize,
    pixels: Vec<u32>,
    alpha: Vec<u8>,
    opaque_rows: Vec<bool>,
    opaque_spans: Vec<Vec<(usize, usize)>>,
    translucent_spans: Vec<Vec<(usize, usize)>>,
}

impl CachedRasterRows {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width * height],
            alpha: vec![0; width * height],
            opaque_rows: vec![true; height],
            opaque_spans: vec![Vec::new(); height],
            translucent_spans: vec![Vec::new(); height],
        }
    }

    fn rasterize_row(
        &mut self,
        request: &RgbaBlitRequest<'_>,
        source_width: u32,
        y: usize,
        source_y: f32,
    ) {
        let mut opaque_span_start = None;
        let mut translucent_span_start = None;
        for x in 0..self.width {
            let source_x = sample_position(x, source_width as f32, self.width);
            let sample = rgba_sample(request, source_x, source_y);
            self.record_sample(
                y,
                x,
                sample,
                &mut opaque_span_start,
                &mut translucent_span_start,
            );
        }
        self.close_spans(y, self.width, opaque_span_start, translucent_span_start);
    }

    fn record_sample(
        &mut self,
        y: usize,
        x: usize,
        sample: [u8; RGBA_CHANNEL_COUNT],
        opaque_span_start: &mut Option<usize>,
        translucent_span_start: &mut Option<usize>,
    ) {
        let offset = y * self.width + x;
        self.pixels[offset] = packed_rgb(sample);
        let sample_alpha = rgba_alpha(sample);
        self.alpha[offset] = sample_alpha;
        self.opaque_rows[y] &= sample_alpha == u8::MAX;
        match sample_alpha {
            0 => self.close_spans(
                y,
                x,
                opaque_span_start.take(),
                translucent_span_start.take(),
            ),
            u8::MAX => {
                self.close_spans(y, x, None, translucent_span_start.take());
                opaque_span_start.get_or_insert(x);
            }
            _ => {
                self.close_spans(y, x, opaque_span_start.take(), None);
                translucent_span_start.get_or_insert(x);
            }
        }
    }

    fn close_spans(
        &mut self,
        y: usize,
        end: usize,
        opaque_start: Option<usize>,
        translucent_start: Option<usize>,
    ) {
        if let Some(start) = opaque_start {
            self.opaque_spans[y].push((start, end));
        }
        if let Some(start) = translucent_start {
            self.translucent_spans[y].push((start, end));
        }
    }

    fn into_surface(self) -> CachedImageSurface {
        CachedImageSurface {
            key: CachedImageKey::placeholder(),
            width: self.width,
            height: self.height,
            pixels: self.pixels,
            alpha: self.alpha,
            opaque_rows: self.opaque_rows,
            opaque_spans: self.opaque_spans,
            translucent_spans: self.translucent_spans,
        }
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
