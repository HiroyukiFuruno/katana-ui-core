use super::{
    Canvas, EXPORT_MEDIA_FRAME_TOP_MARGIN, ImageDrawGeometry, NODE_GAP, UiNode, UiTreeRenderArea,
    UiVisualRole, dimension_px, image_target_size, logical_image_extent,
    logical_image_height_exact, logical_image_width_exact, raster_scaled_extent,
    transformed_image_blit_request, try_blit_cached_image,
};

impl ImageDrawGeometry {
    pub(super) fn resolve(
        canvas: &Canvas,
        node: &UiNode,
        x: usize,
        y: usize,
        area: UiTreeRenderArea,
    ) -> Self {
        let image = &node.props().image_surface;
        let max_width = area.width.saturating_sub(x.saturating_sub(area.x)).max(1);
        let requested_height = dimension_px(&node.props().common.height);
        let media_frame = matches!(
            node.props().visual_role,
            UiVisualRole::MediaFrame | UiVisualRole::ExportMediaFrame
        );
        let (target_width, target_height) = image_target_size(
            logical_image_width_exact(image),
            logical_image_height_exact(image),
            max_width,
            requested_height,
        );
        let fixed_display_extent =
            !uses_reference_capture_extent(canvas, image, max_width, media_frame);
        let draw_width = raster_scaled_extent(
            target_width,
            canvas.scale_factor(),
            canvas.raster_scale_factor(),
            fixed_display_extent,
        );
        let draw_height = raster_scaled_extent(
            target_height,
            canvas.scale_factor(),
            canvas.raster_scale_factor(),
            fixed_display_extent,
        );
        let base_x = if media_frame {
            x.saturating_add(max_width.saturating_sub(draw_width) / 2)
        } else {
            x
        };
        let base_y = image_base_y(node, y, requested_height, draw_height, media_frame);
        Self {
            max_width,
            target_height,
            draw_width,
            draw_height,
            base_x,
            scrolled_base_y: (base_y as i64).saturating_sub(area.scroll_y.round().max(0.0) as i64),
            container_height: image_container_height(requested_height, draw_height, media_frame),
            media_frame,
        }
    }
}

pub(super) fn uses_reference_capture_extent(
    canvas: &Canvas,
    image: &katana_ui_core::render_model::UiImageSurfaceProps,
    max_width: usize,
    media_frame: bool,
) -> bool {
    media_frame
        && canvas.uses_reference_capture_image_surface_extents()
        && logical_image_extent(image.width, image.content_scale) as f32 <= max_width as f32
}

pub(super) fn image_base_y(
    node: &UiNode,
    y: usize,
    requested_height: usize,
    draw_height: usize,
    media_frame: bool,
) -> usize {
    if node.props().visual_role == UiVisualRole::ExportMediaFrame {
        y.saturating_add(EXPORT_MEDIA_FRAME_TOP_MARGIN)
    } else if media_frame && requested_height > draw_height {
        y.saturating_add(requested_height.saturating_sub(draw_height) / 2)
    } else {
        y
    }
}

pub(super) fn draw_image_pixels(
    canvas: &mut Canvas,
    image: &katana_ui_core::render_model::UiImageSurfaceProps,
    x: usize,
    y: usize,
    geometry: ImageDrawGeometry,
) {
    if let Some(request) = transformed_image_blit_request(
        image,
        geometry.base_x,
        geometry.scrolled_base_y,
        geometry.draw_width,
        geometry.draw_height,
        x,
        y,
        geometry.max_width,
        geometry.container_height,
    ) {
        canvas.with_clip(
            x,
            y,
            geometry.max_width,
            geometry.container_height,
            &mut |canvas| {
                if !try_blit_cached_image(
                    canvas,
                    image,
                    request,
                    geometry.draw_width,
                    geometry.draw_height,
                ) {
                    canvas.blit_rgba(request);
                }
            },
        );
    }
}

pub(super) fn record_image_selection(
    canvas: &mut Canvas,
    node: &UiNode,
    image: &katana_ui_core::render_model::UiImageSurfaceProps,
    geometry: ImageDrawGeometry,
) {
    if node.props().common.selectable && !image.selection_text.is_empty() {
        canvas.record_text_run(
            &image.selection_text,
            geometry.base_x,
            scrolled_text_y(geometry.scrolled_base_y),
            geometry.draw_width,
            geometry.draw_height,
        );
    }
}

pub(super) fn image_advance(requested_height: usize, target_height: usize) -> usize {
    if requested_height > 0 {
        requested_height
    } else {
        target_height.saturating_add(NODE_GAP)
    }
}

pub(super) fn image_container_height(
    requested_height: usize,
    draw_height: usize,
    media_frame: bool,
) -> usize {
    if requested_height == 0 {
        return draw_height;
    }
    if media_frame {
        requested_height.max(draw_height)
    } else {
        requested_height
    }
}

pub(super) fn scrolled_text_y(scrolled_base_y: i64) -> usize {
    if scrolled_base_y.is_negative() {
        0
    } else {
        scrolled_base_y as usize
    }
}
