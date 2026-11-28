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
        let width = logical_image_width_exact(image);
        let height = logical_image_height_exact(image);
        let max_width = area.width.saturating_sub(x.saturating_sub(area.x)).max(1);
        let requested_height = dimension_px(&node.props().common.height);
        let media_frame = is_media_frame(&node.props().visual_role);
        let (target_width, target_height) =
            image_target_size(width, height, max_width, requested_height);
        let intrinsic_width = logical_image_extent(image.width, image.content_scale) as f32;
        let reference_capture_raster_extent = media_frame
            && canvas.uses_reference_capture_image_surface_extents()
            && intrinsic_width <= max_width as f32;
        let fixed_display_extent = !reference_capture_raster_extent;
        let (draw_width, draw_height) =
            scaled_image_size(canvas, (target_width, target_height), fixed_display_extent);
        let (base_x, base_y) = image_origin(
            &node.props().visual_role,
            x,
            *y,
            max_width,
            (draw_width, draw_height),
            requested_height,
        );
        let scrolled_base_y = (base_y as i64).saturating_sub(area.scroll_y.round().max(0.0) as i64);
        let container_height = image_container_height(requested_height, draw_height, media_frame);
        if media_frame {
            canvas.fill_rect(x, *y, max_width, container_height, palette.background);
        }
        paint_placed_image(
            canvas,
            image,
            node.props().common.selectable,
            ImageDrawBounds {
                base_x,
                scrolled_base_y,
                draw_width,
                draw_height,
                clip_x: x,
                clip_y: *y,
                max_width,
                container_height,
            },
        );
        let advance = if requested_height > 0 {
            requested_height
        } else {
            target_height.saturating_add(NODE_GAP)
        };
        *y = y.saturating_add(advance);
    }
}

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

fn scaled_image_size(
    canvas: &Canvas,
    target_size: (usize, usize),
    fixed_display_extent: bool,
) -> (usize, usize) {
    let draw_width = raster_scaled_extent(
        target_size.0,
        canvas.scale_factor(),
        canvas.raster_scale_factor(),
        fixed_display_extent,
    );
    let draw_height = raster_scaled_extent(
        target_size.1,
        canvas.scale_factor(),
        canvas.raster_scale_factor(),
        fixed_display_extent,
    );
    (draw_width, draw_height)
}

fn image_origin(
    role: &UiVisualRole,
    x: usize,
    y: usize,
    max_width: usize,
    draw_size: (usize, usize),
    requested_height: usize,
) -> (usize, usize) {
    let media_frame = is_media_frame(role);
    let (draw_width, draw_height) = draw_size;
    let base_x = if media_frame {
        x.saturating_add(max_width.saturating_sub(draw_width) / 2)
    } else {
        x
    };
    let base_y = if *role == UiVisualRole::ExportMediaFrame {
        y.saturating_add(EXPORT_MEDIA_FRAME_TOP_MARGIN)
    } else if media_frame && requested_height > draw_height {
        y.saturating_add(requested_height.saturating_sub(draw_height) / 2)
    } else {
        y
    };
    (base_x, base_y)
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

fn image_container_height(requested_height: usize, draw_height: usize, media_frame: bool) -> usize {
    if requested_height == 0 {
        return draw_height;
    }
    if media_frame {
        requested_height.max(draw_height)
    } else {
        requested_height
    }
}

fn scrolled_text_y(scrolled_base_y: i64) -> usize {
    if scrolled_base_y.is_negative() {
        0
    } else {
        scrolled_base_y as usize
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

fn is_media_frame(role: &UiVisualRole) -> bool {
    matches!(
        role,
        UiVisualRole::MediaFrame | UiVisualRole::ExportMediaFrame
    )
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
