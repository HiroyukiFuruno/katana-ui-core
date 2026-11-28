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

impl ImageDrawGeometry {
    fn resolve(canvas: &Canvas, node: &UiNode, x: usize, y: usize, area: UiTreeRenderArea) -> Self {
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

fn uses_reference_capture_extent(
    canvas: &Canvas,
    image: &katana_ui_core::render_model::UiImageSurfaceProps,
    max_width: usize,
    media_frame: bool,
) -> bool {
    media_frame
        && canvas.uses_reference_capture_image_surface_extents()
        && logical_image_extent(image.width, image.content_scale) as f32 <= max_width as f32
}

fn image_base_y(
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

fn draw_image_pixels(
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

fn record_image_selection(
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

fn image_advance(requested_height: usize, target_height: usize) -> usize {
    if requested_height > 0 {
        requested_height
    } else {
        target_height.saturating_add(NODE_GAP)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;
    use crate::test_assert::KucTestExpect;
    use katana_ui_core::render_model::{
        UiDimension, UiImageSurfaceProps, UiImageSurfaceTransform, UiNodeKind,
    };
    use katana_ui_core::theme::ThemeSnapshot;

    #[test]
    fn image_geometry_helpers_cover_negative_scroll_and_scale_boundaries() {
        assert_eq!(0, scrolled_text_y(-1));
        assert_eq!(8, raster_scaled_extent(8, 2.0, 1.0, false));
        assert_eq!(1.0, normalized_scale_factor(f32::NAN));
    }

    #[test]
    fn image_renderer_preserves_media_frame_selection_and_export_offsets() {
        let (image, renderer, palette, area) = image_render_fixture();
        assert_standard_image_render(&renderer, palette, area, &image);
        assert_media_and_export_image_render(&renderer, palette, area, &image);
        assert_image_geometry_helpers();
    }

    fn image_render_fixture() -> (
        UiImageSurfaceProps,
        UiTreeCanvasRenderer,
        UiTreeCanvasPalette,
        UiTreeRenderArea,
    ) {
        let image = UiImageSurfaceProps::new("image", 8, 4, vec![0xaa; 8 * 4 * 4])
            .kuc_expect("test image must be valid")
            .content_scale(200)
            .display_size(4, 2)
            .selection_text("image text")
            .transform(UiImageSurfaceTransform::new(125, -1, 1));
        let theme = ThemeSnapshot::dark();
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let renderer = UiTreeCanvasRenderer::new(theme);
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 24,
            height: 24,
            scroll_y: 1.0,
        };
        (image, renderer, palette, area)
    }

    fn assert_standard_image_render(
        renderer: &UiTreeCanvasRenderer,
        palette: UiTreeCanvasPalette,
        area: UiTreeRenderArea,
        image: &UiImageSurfaceProps,
    ) {
        let standard = UiNode::new(UiNodeKind::ImageSurface, "")
            .image_surface(image.clone())
            .selectable(true);
        let mut standard_canvas = Canvas::new(24, 24, palette.background);
        let mut standard_y = 0;
        renderer.draw_image(
            &mut standard_canvas,
            &standard,
            0,
            &mut standard_y,
            area,
            palette,
        );
        assert!(standard_y > 0);
        assert!(
            standard_canvas
                .text_runs()
                .iter()
                .any(|run| run.text() == "image text")
        );
    }

    fn assert_media_and_export_image_render(
        renderer: &UiTreeCanvasRenderer,
        palette: UiTreeCanvasPalette,
        area: UiTreeRenderArea,
        image: &UiImageSurfaceProps,
    ) {
        let media = UiNode::new(UiNodeKind::ImageSurface, "")
            .image_surface(image.clone())
            .visual_role(UiVisualRole::MediaFrame)
            .height(UiDimension::Px(12));
        let mut media_canvas =
            Canvas::new_scaled_with_raster_scale(24, 24, 1.0, 2.0, palette.background)
                .with_reference_capture_image_surface_extents();
        let mut media_y = 0;
        renderer.draw_image(&mut media_canvas, &media, 0, &mut media_y, area, palette);
        assert_eq!(12, media_y);

        let export = UiNode::new(UiNodeKind::ImageSurface, "")
            .image_surface(image.clone())
            .visual_role(UiVisualRole::ExportMediaFrame)
            .height(UiDimension::Px(12));
        let mut export_canvas = Canvas::new(24, 32, palette.background);
        let mut export_y = 0;
        renderer.draw_image(&mut export_canvas, &export, 0, &mut export_y, area, palette);
        assert_eq!(12, export_y);
    }

    fn assert_image_geometry_helpers() {
        assert_eq!(5, image_container_height(0, 5, false));
        assert_eq!(7, image_container_height(7, 5, true));
        assert_eq!(7, image_container_height(7, 5, false));
        assert_eq!(4, scrolled_text_y(4));
        assert_eq!(6, raster_scaled_extent(3, 1.0, 2.0, false));
        assert_eq!(2.0, normalized_scale_factor(2.0));
    }
}
