use super::types::{
    ContextMenuAdapterError, ContextMenuPaintOperation, ContextMenuPaintOperationKind,
    ContextMenuPaintPlan, ContextMenuPaintStyle, ContextMenuPaintTexture,
    ContextMenuPresentationItem, ContextMenuRasterStyle, ICON_LABEL_GAP_PX, ICON_SIZE_PX,
    ITEM_LEFT_PADDING_PX, ITEM_TOP_PADDING_PX, MENU_MIN_WIDTH_PX, MENU_PADDING_PX, ROW_HEIGHT_PX,
};

use crate::egui::text_surface::SharedTextMetrics;

use crate::egui::texture_cache::RgbaTextureCache;

use crate::molecule::RgbaColor;

use crate::render_model::{RGBA_CHANNEL_COUNT, UiRect, UiTextSpan, UiTextSpanStyle};

use crate::svg_raster::{UiSvgRasterRequest, UiSvgRasterizer};

use crate::text_raster::{
    PlatformTextMetricsRequest, PlatformTextRasterRequest, PlatformTextRasterizer,
};

#[path = "paint/render.rs"]
mod render;

pub(super) struct ContextMenuMeasuredPlan {
    pub(super) plan: ContextMenuPaintPlan,
    pub(super) width: u32,
    pub(super) height: u32,
}

struct RenderedRow {
    item: ContextMenuPresentationItem,
    icon: Option<ContextMenuPaintTexture>,
    label: ContextMenuPaintTexture,
    width: u32,
}

fn plan_for_rows(
    bounds: UiRect,
    rows: &[RenderedRow],
    style: &ContextMenuPaintStyle,
) -> ContextMenuPaintPlan {
    let mut operations = vec![fill(bounds, bounds, style.background_rgba)];
    for (index, row) in rows.iter().enumerate() {
        let row_bounds = UiRect::new(
            bounds.x,
            bounds
                .y
                .saturating_add(MENU_PADDING_PX as i32)
                .saturating_add((index as i32).saturating_mul(ROW_HEIGHT_PX as i32)),
            bounds.width,
            ROW_HEIGHT_PX,
        );
        let color = if row.item.enabled {
            style.highlighted_rgba
        } else {
            style.disabled_rgba
        };
        operations.push(fill(bounds, row_bounds, color));
        let mut x = row_bounds.x.saturating_add(ITEM_LEFT_PADDING_PX);
        if let Some(icon) = &row.icon {
            operations.push(texture(
                bounds,
                UiRect::new(
                    x,
                    row_bounds.y.saturating_add(ITEM_TOP_PADDING_PX),
                    icon.width,
                    icon.height,
                ),
                icon.clone(),
            ));
            x = x
                .saturating_add_unsigned(icon.width)
                .saturating_add(ICON_LABEL_GAP_PX);
        }
        operations.push(texture(
            bounds,
            UiRect::new(
                x,
                row_bounds.y.saturating_add(ITEM_TOP_PADDING_PX),
                row.label.width,
                row.label.height,
            ),
            row.label.clone(),
        ));
    }
    ContextMenuPaintPlan {
        surface_bounds: bounds,
        operations,
    }
}

fn raster_label(
    rasterizer: &mut PlatformTextRasterizer,
    metrics: &SharedTextMetrics,
    item: &ContextMenuPresentationItem,
    style: &ContextMenuRasterStyle,
    scale_factor: f32,
) -> Result<ContextMenuPaintTexture, ContextMenuAdapterError> {
    let measured = metrics.borrow_mut().measure_text(
        rasterizer,
        &PlatformTextMetricsRequest::from_text(
            item.label.clone(),
            style.font.clone(),
            scale_factor,
        ),
    )?;
    let raster = rasterizer.rasterize(&PlatformTextRasterRequest {
        spans: UiTextSpan::emoji_marked_spans(
            &item.label,
            UiTextSpanStyle {
                color_rgba: style.text_color_rgba,
                ..UiTextSpanStyle::default()
            },
        ),
        font: style.font.clone(),
        fallback_color_rgba: style.text_color_rgba,
        line_height_px: measured.line_height_px,
        max_width_px: None,
        scale_factor,
    })?;
    Ok(ContextMenuPaintTexture {
        identity: format!("context-menu-label:{}:{}", item.id, item.label),
        width: raster.width as u32,
        height: raster.height as u32,
        rgba_pixels: raster.rgba_pixels.iter().flatten().copied().collect(),
    })
}

fn fill(
    clip_bounds: UiRect,
    bounds: UiRect,
    color_rgba: [u8; RGBA_CHANNEL_COUNT],
) -> ContextMenuPaintOperation {
    ContextMenuPaintOperation {
        clip_bounds,
        kind: ContextMenuPaintOperationKind::Fill { bounds, color_rgba },
    }
}

#[path = "paint/plan_translate.rs"]
mod plan_translate;
use plan_translate::texture;
pub(super) use plan_translate::{measure_and_build_plan, paint_plan, translate_plan};
