use super::{
    EguiTextSurfaceDrawLayer, EguiTextSurfaceError, EguiTextSurfaceFrameRecord, RasterFrame,
    SharedTextMetrics, TextSurfaceAnnotationStyle, TextSurfacePaintPlan, TextSurfacePaintStyle,
    TextSurfaceRasterStyle, bottom_stroke, clip_to_viewport, fill, gutter_bounds,
    gutter_label_bounds, marker_texture_operation, rasterize_gutter_label, texture,
    texture_from_raster, top_stroke,
};

use crate::svg_raster::UiSvgRasterizer;

use crate::text_raster::PlatformTextRasterizer;

fn append_texture_operations(
    operations: &mut Vec<super::TextSurfacePaintOperation>,
    raster: &RasterFrame,
    placeholder: Option<&RasterFrame>,
    record: &EguiTextSurfaceFrameRecord,
) {
    let frame = &record.frame;
    if let (Some(placeholder), Some(bounds)) = (placeholder, record.placeholder_texture_bounds) {
        operations.push(texture(
            EguiTextSurfaceDrawLayer::PlaceholderTexture,
            frame.viewport_bounds,
            bounds,
            texture_from_raster(placeholder.identity.clone(), &placeholder.raster),
        ));
    }
    operations.push(texture(
        EguiTextSurfaceDrawLayer::TextTexture,
        frame.viewport_bounds,
        record.texture_bounds,
        texture_from_raster(raster.identity.clone(), &raster.raster),
    ));
}

fn append_preedit_operations(
    operations: &mut Vec<super::TextSurfacePaintOperation>,
    frame: &crate::text_surface::TextSurfaceFrameRecord,
    style: &TextSurfacePaintStyle,
) {
    if let Some(preedit) = frame.preedit.as_ref() {
        for bounds in &preedit.rects {
            operations.push(fill(
                EguiTextSurfaceDrawLayer::Preedit,
                frame.viewport_bounds,
                clip_to_viewport(bottom_stroke(*bounds), frame.viewport_bounds),
                style.preedit_rgba,
            ));
        }
    }
}

fn append_annotation_operations(
    operations: &mut Vec<super::TextSurfacePaintOperation>,
    frame: &crate::text_surface::TextSurfaceFrameRecord,
    style: &TextSurfacePaintStyle,
) {
    for annotation in &frame.annotations {
        let color = style.annotation_color(&annotation.visual_role);
        for bounds in &annotation.rects {
            match annotation.style {
                TextSurfaceAnnotationStyle::Underline => operations.push(fill(
                    EguiTextSurfaceDrawLayer::Annotation,
                    frame.viewport_bounds,
                    clip_to_viewport(bottom_stroke(*bounds), frame.viewport_bounds),
                    color,
                )),
                TextSurfaceAnnotationStyle::Outline => {
                    operations.push(fill(
                        EguiTextSurfaceDrawLayer::Annotation,
                        frame.viewport_bounds,
                        clip_to_viewport(top_stroke(*bounds), frame.viewport_bounds),
                        color,
                    ));
                    operations.push(fill(
                        EguiTextSurfaceDrawLayer::Annotation,
                        frame.viewport_bounds,
                        clip_to_viewport(bottom_stroke(*bounds), frame.viewport_bounds),
                        color,
                    ));
                }
                TextSurfaceAnnotationStyle::Fill => operations.push(fill(
                    EguiTextSurfaceDrawLayer::Annotation,
                    frame.viewport_bounds,
                    clip_to_viewport(*bounds, frame.viewport_bounds),
                    color,
                )),
            }
        }
    }
}

#[path = "plan/append_gutter_operations.rs"]
mod append_gutter_operations;
pub(super) use append_gutter_operations::build_paint_plan;
