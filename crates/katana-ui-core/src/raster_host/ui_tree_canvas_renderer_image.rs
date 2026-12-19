use crate::raster_host::UiTreeCanvasRenderer;

use crate::raster_host::canvas::Canvas;

use crate::raster_host::ui_tree_canvas_hit_metrics::{NODE_GAP, dimension_px};

use crate::raster_host::ui_tree_canvas_image_blit::transformed_image_blit_request;

use crate::raster_host::ui_tree_canvas_image_cache::try_blit_cached_image;

use crate::raster_host::ui_tree_canvas_image_metrics::{
    image_target_size, logical_image_extent, logical_image_height_exact, logical_image_width_exact,
};

use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;

use crate::raster_host::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::render_model::{UiNode, UiVisualRole};

const EXPORT_MEDIA_FRAME_TOP_MARGIN: usize = 18;

#[derive(Clone, Copy)]
struct ImageDrawGeometry {
    max_width: usize,
    target_height: usize,
    draw_width: usize,
    draw_height: usize,
    base_x: usize,
    scrolled_base_y: i64,
    container_height: usize,
    media_frame: bool,
}

impl UiTreeCanvasRenderer {
    pub(super) fn draw_image(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let image = &node.props().image_surface;
        let geometry = ImageDrawGeometry::resolve(canvas, node, x, *y, area);
        if geometry.media_frame {
            canvas.fill_rect(
                x,
                *y,
                geometry.max_width,
                geometry.container_height,
                palette.background,
            );
        }
        draw_image_pixels(canvas, image, x, *y, geometry);
        record_image_selection(canvas, node, image, geometry);
        let requested_height = dimension_px(&node.props().common.height);
        let advance = image_advance(requested_height, geometry.target_height);
        *y = y.saturating_add(advance);
    }
}

fn raster_scaled_extent(
    value: usize,
    layout_scale: f32,
    raster_scale: f32,
    fixed_layout_height: bool,
) -> usize {
    if fixed_layout_height {
        return value;
    }
    let layout_scale = normalized_scale_factor(layout_scale);
    let raster_scale = normalized_scale_factor(raster_scale);
    if raster_scale <= layout_scale {
        return value;
    }
    ((value as f64 * f64::from(raster_scale) / f64::from(layout_scale)).round() as usize).max(1)
}

fn normalized_scale_factor(scale_factor: f32) -> f32 {
    if scale_factor.is_finite() && scale_factor >= 1.0 {
        scale_factor
    } else {
        1.0
    }
}

#[cfg(test)]
#[path = "ui_tree_canvas_renderer_image/ui_tree_canvas_renderer_image_tests.rs"]
mod tests;

#[path = "ui_tree_canvas_renderer_image/image_draw_y.rs"]
mod image_draw_y;
use image_draw_y::{draw_image_pixels, image_advance, record_image_selection};
#[cfg(test)]
use image_draw_y::{image_container_height, scrolled_text_y};
