use crate::visual::UiTreeCanvasRenderer;

use crate::visual::canvas::Canvas;

use crate::visual::ui_tree_canvas_hit_metrics::{NODE_GAP, dimension_px};

use crate::visual::ui_tree_canvas_image_blit::transformed_image_blit_request;

use crate::visual::ui_tree_canvas_image_cache::try_blit_cached_image;

use crate::visual::ui_tree_canvas_image_metrics::{
    image_target_size, logical_image_extent, logical_image_height_exact, logical_image_width_exact,
};

use crate::visual::ui_tree_canvas_palette::UiTreeCanvasPalette;

use crate::visual::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::render_model::{UiImageSurfaceProps, UiNode, UiVisualRole};

const EXPORT_MEDIA_FRAME_TOP_MARGIN: usize = 18;

struct ImageDrawBounds {
    base_x: usize,
    scrolled_base_y: i64,
    draw_width: usize,
    draw_height: usize,
    clip_x: usize,
    clip_y: usize,
    max_width: usize,
    container_height: usize,
}

fn paint_placed_image(
    canvas: &mut Canvas,
    image: &UiImageSurfaceProps,
    selectable: bool,
    bounds: ImageDrawBounds,
) {
    let ImageDrawBounds {
        base_x,
        scrolled_base_y,
        draw_width,
        draw_height,
        clip_x,
        clip_y,
        max_width,
        container_height,
    } = bounds;
    if let Some(request) = transformed_image_blit_request(
        image,
        base_x,
        scrolled_base_y,
        draw_width,
        draw_height,
        clip_x,
        clip_y,
        max_width,
        container_height,
    ) {
        canvas.with_clip(clip_x, clip_y, max_width, container_height, &mut |canvas| {
            if !try_blit_cached_image(canvas, image, request, draw_width, draw_height) {
                canvas.blit_rgba(request);
            }
        });
    }
    if selectable && !image.selection_text.is_empty() {
        canvas.record_text_run(
            &image.selection_text,
            base_x,
            scrolled_text_y(scrolled_base_y),
            draw_width,
            draw_height,
        );
    }
}

fn scrolled_text_y(scrolled_base_y: i64) -> usize {
    if scrolled_base_y.is_negative() {
        0
    } else {
        scrolled_base_y as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_geometry_helpers_cover_negative_scroll_and_scale_boundaries() {
        assert_eq!(0, scrolled_text_y(-1));
        assert_eq!(8, raster_scaled_extent(8, 2.0, 1.0, false));
        assert_eq!(1.0, normalized_scale_factor(f32::NAN));
    }
}

#[path = "ui_tree_canvas_renderer_image/image_scaled.rs"]
mod image_scaled;

#[cfg(test)]
use image_scaled::{normalized_scale_factor, raster_scaled_extent};
