use super::{
    ContextMenuAdapterError, ContextMenuMeasuredPlan, ContextMenuPaintOperation,
    ContextMenuPaintOperationKind, ContextMenuPaintPlan, ContextMenuPaintStyle,
    ContextMenuPaintTexture, ContextMenuPresentationItem, ContextMenuRasterStyle,
    ICON_LABEL_GAP_PX, ICON_SIZE_PX, ITEM_LEFT_PADDING_PX, MENU_MIN_WIDTH_PX, MENU_PADDING_PX,
    PlatformTextRasterizer, ROW_HEIGHT_PX, RenderedRow, RgbaColor, RgbaTextureCache,
    SharedTextMetrics, UiRect, UiSvgRasterRequest, UiSvgRasterizer, plan_for_rows, raster_label,
    render,
};

pub(in super::super) fn paint_plan(
    ui: &egui::Ui,
    cache: &mut RgbaTextureCache,
    plan: &ContextMenuPaintPlan,
) {
    render::paint_plan(ui, cache, plan);
}

pub(in super::super) fn measure_and_build_plan(
    text_rasterizer: &mut PlatformTextRasterizer,
    svg_rasterizer: &mut UiSvgRasterizer,
    metrics: &SharedTextMetrics,
    items: &[ContextMenuPresentationItem],
    style: &ContextMenuRasterStyle,
    paint_style: &ContextMenuPaintStyle,
    scale_factor: f32,
) -> Result<ContextMenuMeasuredPlan, ContextMenuAdapterError> {
    let rows = render_rows(
        text_rasterizer,
        svg_rasterizer,
        metrics,
        items,
        style,
        scale_factor,
    )?;
    let width = rows
        .iter()
        .map(|row| row.width)
        .max()
        .unwrap_or(MENU_MIN_WIDTH_PX)
        .max(MENU_MIN_WIDTH_PX);
    let height = u32::try_from(rows.len())
        .unwrap_or(u32::MAX)
        .saturating_mul(ROW_HEIGHT_PX)
        .saturating_add(MENU_PADDING_PX.saturating_mul(2));
    Ok(ContextMenuMeasuredPlan {
        plan: plan_for_rows(UiRect::new(0, 0, width, height), &rows, paint_style),
        width,
        height,
    })
}

pub(in super::super) fn translate_plan(
    measured: &ContextMenuMeasuredPlan,
    bounds: UiRect,
    vertical_scroll_offset: f32,
) -> ContextMenuPaintPlan {
    let delta_x = bounds.x;
    let delta_y = bounds
        .y
        .saturating_sub(vertical_scroll_offset.round() as i32);
    ContextMenuPaintPlan {
        surface_bounds: bounds,
        operations: measured
            .plan
            .operations
            .iter()
            .map(|operation| translate_operation(operation, bounds, delta_x, delta_y))
            .collect(),
    }
}

pub(super) fn render_rows(
    text_rasterizer: &mut PlatformTextRasterizer,
    svg_rasterizer: &mut UiSvgRasterizer,
    metrics: &SharedTextMetrics,
    items: &[ContextMenuPresentationItem],
    style: &ContextMenuRasterStyle,
    scale_factor: f32,
) -> Result<Vec<RenderedRow>, ContextMenuAdapterError> {
    items
        .iter()
        .map(|item| {
            let label = raster_label(text_rasterizer, metrics, item, style, scale_factor)?;
            let icon = item
                .icon
                .as_ref()
                .map(|icon| raster_icon(svg_rasterizer, icon, style, scale_factor))
                .transpose()?;
            let width = u32::try_from(ITEM_LEFT_PADDING_PX)
                .unwrap_or_default()
                .saturating_add(label.width)
                .saturating_add(icon.as_ref().map_or(0, |texture| texture.width))
                .saturating_add(u32::from(icon.is_some()) * ICON_LABEL_GAP_PX as u32)
                .saturating_add(u32::try_from(ITEM_LEFT_PADDING_PX).unwrap_or_default());
            Ok(RenderedRow {
                item: item.clone(),
                icon,
                label,
                width,
            })
        })
        .collect()
}

pub(super) fn raster_icon(
    rasterizer: &mut UiSvgRasterizer,
    icon: &crate::render_model::UiIconProps,
    style: &ContextMenuRasterStyle,
    scale_factor: f32,
) -> Result<ContextMenuPaintTexture, ContextMenuAdapterError> {
    let size = (ICON_SIZE_PX as f32 * scale_factor).ceil() as u32;
    let [red, green, blue, alpha] = style.icon_color_rgba;
    let raster = rasterizer.rasterize(&UiSvgRasterRequest {
        icon: icon.clone(),
        width_px: size,
        height_px: size,
        color: RgbaColor::new(red, green, blue, alpha),
    })?;
    Ok(ContextMenuPaintTexture {
        identity: format!("context-menu-icon:{}", raster.metadata.cache_key),
        width: raster.width_px,
        height: raster.height_px,
        rgba_pixels: raster.rgba_unmultiplied,
    })
}

pub(super) fn texture(
    clip_bounds: UiRect,
    bounds: UiRect,
    texture: ContextMenuPaintTexture,
) -> ContextMenuPaintOperation {
    ContextMenuPaintOperation {
        clip_bounds,
        kind: ContextMenuPaintOperationKind::Texture { bounds, texture },
    }
}

pub(super) fn translate_operation(
    source: &ContextMenuPaintOperation,
    clip_bounds: UiRect,
    delta_x: i32,
    delta_y: i32,
) -> ContextMenuPaintOperation {
    let translate = |bounds: UiRect| {
        UiRect::new(
            bounds.x.saturating_add(delta_x),
            bounds.y.saturating_add(delta_y),
            bounds.width,
            bounds.height,
        )
    };
    let kind = match &source.kind {
        ContextMenuPaintOperationKind::Fill { bounds, color_rgba } => {
            ContextMenuPaintOperationKind::Fill {
                bounds: translate(*bounds),
                color_rgba: *color_rgba,
            }
        }
        ContextMenuPaintOperationKind::Texture { bounds, texture } => {
            ContextMenuPaintOperationKind::Texture {
                bounds: translate(*bounds),
                texture: texture.clone(),
            }
        }
    };
    ContextMenuPaintOperation { clip_bounds, kind }
}
