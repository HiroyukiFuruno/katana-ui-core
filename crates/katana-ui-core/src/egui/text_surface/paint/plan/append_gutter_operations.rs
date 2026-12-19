use super::{
    EguiTextSurfaceDrawLayer, EguiTextSurfaceError, EguiTextSurfaceFrameRecord,
    PlatformTextRasterizer, RasterFrame, SharedTextMetrics, TextSurfacePaintPlan,
    TextSurfacePaintStyle, TextSurfaceRasterStyle, UiSvgRasterizer, append_annotation_operations,
    append_preedit_operations, append_texture_operations, clip_to_viewport, fill, gutter_bounds,
    gutter_label_bounds, marker_texture_operation, rasterize_gutter_label, texture,
    texture_from_raster,
};

pub(in super::super) fn build_paint_plan(
    rasterizer: &mut PlatformTextRasterizer,
    svg_rasterizer: &mut UiSvgRasterizer,
    raster: &RasterFrame,
    placeholder: Option<&RasterFrame>,
    record: &EguiTextSurfaceFrameRecord,
    style: &TextSurfacePaintStyle,
    raster_style: &TextSurfaceRasterStyle,
    scale_factor: f32,
    metrics: &SharedTextMetrics,
) -> Result<TextSurfacePaintPlan, EguiTextSurfaceError> {
    let frame = &record.frame;
    let gutter_bounds = gutter_bounds(frame);
    let mut operations = vec![fill(
        EguiTextSurfaceDrawLayer::Background,
        frame.surface_bounds,
        frame.surface_bounds,
        style.background_rgba,
    )];
    append_gutter_operations(
        &mut operations,
        rasterizer,
        svg_rasterizer,
        frame,
        gutter_bounds,
        style,
        raster_style,
        scale_factor,
        metrics,
    )?;
    append_selection_operations(&mut operations, frame, style);
    append_preedit_operations(&mut operations, frame, style);
    append_annotation_operations(&mut operations, frame, style);
    append_texture_operations(&mut operations, raster, placeholder, record);
    if frame.selection.caret.width > 0 && frame.selection.caret.height > 0 {
        operations.push(fill(
            EguiTextSurfaceDrawLayer::Caret,
            frame.viewport_bounds,
            clip_to_viewport(frame.selection.caret, frame.viewport_bounds),
            style.caret_rgba,
        ));
    }
    Ok(TextSurfacePaintPlan {
        surface_bounds: frame.surface_bounds,
        viewport_bounds: frame.viewport_bounds,
        operations,
    })
}

pub(super) fn append_gutter_operations(
    operations: &mut Vec<super::super::TextSurfacePaintOperation>,
    rasterizer: &mut PlatformTextRasterizer,
    svg_rasterizer: &mut UiSvgRasterizer,
    frame: &crate::text_surface::TextSurfaceFrameRecord,
    gutter_bounds: crate::render_model::UiRect,
    style: &TextSurfacePaintStyle,
    raster_style: &TextSurfaceRasterStyle,
    scale_factor: f32,
    metrics: &SharedTextMetrics,
) -> Result<(), EguiTextSurfaceError> {
    for gutter in &frame.gutter {
        append_gutter_operation(
            operations,
            rasterizer,
            svg_rasterizer,
            gutter,
            gutter_bounds,
            style,
            raster_style,
            scale_factor,
            metrics,
        )?;
    }
    Ok(())
}

pub(super) fn append_gutter_operation(
    operations: &mut Vec<super::super::TextSurfacePaintOperation>,
    rasterizer: &mut PlatformTextRasterizer,
    svg_rasterizer: &mut UiSvgRasterizer,
    gutter: &crate::text_surface::TextSurfaceGutterFrame,
    gutter_bounds: crate::render_model::UiRect,
    style: &TextSurfacePaintStyle,
    raster_style: &TextSurfaceRasterStyle,
    scale_factor: f32,
    metrics: &SharedTextMetrics,
) -> Result<(), EguiTextSurfaceError> {
    let label_style = gutter_label_style(gutter, style, raster_style);
    operations.push(fill(
        EguiTextSurfaceDrawLayer::Gutter,
        gutter_bounds,
        gutter.bounds,
        style
            .gutter_background_rgba(&gutter.visual_role, gutter.active, gutter.hovered)
            .unwrap_or(style.gutter_background_rgba),
    ));
    let label_raster = rasterize_gutter_label(
        rasterizer,
        &gutter.display_label,
        &label_style,
        scale_factor,
        metrics,
    )?;
    let identity = format!(
        "gutter:{}:{}:{}:{label_style:?}",
        gutter.logical_row, gutter.visual_role, gutter.display_label,
    );
    operations.push(texture(
        EguiTextSurfaceDrawLayer::Gutter,
        gutter_bounds,
        gutter_label_bounds(gutter.bounds, &label_raster, scale_factor),
        texture_from_raster(identity, &label_raster),
    ));
    if let Some(operation) = marker_texture_operation(
        svg_rasterizer,
        gutter,
        gutter_bounds,
        style
            .gutter_foreground_rgba(&gutter.visual_role, gutter.active, gutter.hovered)
            .unwrap_or(style.caret_rgba),
    )? {
        operations.push(operation);
    }
    Ok(())
}

pub(super) fn gutter_label_style(
    gutter: &crate::text_surface::TextSurfaceGutterFrame,
    style: &TextSurfacePaintStyle,
    raster_style: &TextSurfaceRasterStyle,
) -> TextSurfaceRasterStyle {
    let mut label_style = raster_style.clone();
    let foreground =
        style.gutter_foreground_rgba(&gutter.visual_role, gutter.active, gutter.hovered);
    if gutter.active || gutter.hovered {
        label_style.fallback_color_rgba = foreground.unwrap_or(label_style.fallback_color_rgba);
    } else if let Some(paint) = style.gutter_paint(&gutter.visual_role) {
        label_style.fallback_color_rgba = paint.foreground_rgba;
    }
    label_style
}

pub(super) fn append_selection_operations(
    operations: &mut Vec<super::super::TextSurfacePaintOperation>,
    frame: &crate::text_surface::TextSurfaceFrameRecord,
    style: &TextSurfacePaintStyle,
) {
    for bounds in &frame.selection.rects {
        operations.push(fill(
            EguiTextSurfaceDrawLayer::Selection,
            frame.viewport_bounds,
            clip_to_viewport(*bounds, frame.viewport_bounds),
            style.selection_rgba,
        ));
    }
}
