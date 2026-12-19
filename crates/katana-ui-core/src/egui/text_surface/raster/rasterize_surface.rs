use super::{
    EguiTextSurfaceError, FontFamily, PlatformTextMetricsRequest, PlatformTextRaster,
    PlatformTextRasterRequest, PlatformTextRasterizer, RasterFrame, SharedTextMetrics, TextSurface,
    TextSurfacePoint, TextSurfaceRasterStyle, UiTextSpan, UiTextSpanStyle, composed_layout,
    empty_layout,
};

pub(in super::super) fn rasterize_surface(
    rasterizer: &mut PlatformTextRasterizer,
    surface: &TextSurface,
    style: &TextSurfaceRasterStyle,
    max_width_px: f32,
    scale_factor: f32,
    identity: String,
    metrics: &SharedTextMetrics,
) -> Result<RasterFrame, EguiTextSurfaceError> {
    record_metrics(
        metrics,
        rasterizer,
        &surface.state().text_area.value,
        &style.font,
        scale_factor,
    )?;
    let request = PlatformTextRasterRequest {
        spans: surface_spans(surface, style),
        font: style.font.clone(),
        fallback_color_rgba: style.fallback_color_rgba,
        line_height_px: style.line_height_px,
        max_width_px: Some(max_width_px.max(1.0)),
        scale_factor,
    };
    let raster = rasterizer.rasterize(&request)?;
    Ok(RasterFrame { raster, identity })
}

pub(in super::super) fn rasterize_placeholder(
    rasterizer: &mut PlatformTextRasterizer,
    surface: &TextSurface,
    style: &TextSurfaceRasterStyle,
    max_width_px: f32,
    scale_factor: f32,
    identity: String,
    metrics: &SharedTextMetrics,
) -> Result<Option<RasterFrame>, EguiTextSurfaceError> {
    let state = &surface.state().text_area;
    let placeholder = &surface.props().text_area.options().placeholder;
    if !state.value.is_empty() || state.composition.is_some() || placeholder.is_empty() {
        return Ok(None);
    }
    record_metrics(metrics, rasterizer, placeholder, &style.font, scale_factor)?;
    let request = PlatformTextRasterRequest {
        spans: UiTextSpan::emoji_marked_spans(placeholder, base_span_style(style)),
        font: style.font.clone(),
        fallback_color_rgba: style.fallback_color_rgba,
        line_height_px: style.line_height_px,
        max_width_px: Some(max_width_px.max(1.0)),
        scale_factor,
    };
    let raster = rasterizer.rasterize(&request)?;
    Ok(Some(RasterFrame { raster, identity }))
}

pub(in super::super) fn layout_for_surface(
    frame: &RasterFrame,
    surface: &TextSurface,
    origin: TextSurfacePoint,
) -> crate::text_surface::TextSurfaceLayout {
    if surface.state().text_area.value.is_empty() && surface.state().text_area.composition.is_none()
    {
        return empty_layout(frame.identity.clone(), surface, origin);
    }
    composed_layout(&frame.raster, surface, origin, frame.identity.clone())
}

pub(in super::super) fn rasterize_gutter_label(
    rasterizer: &mut PlatformTextRasterizer,
    label: &str,
    style: &TextSurfaceRasterStyle,
    scale_factor: f32,
    metrics: &SharedTextMetrics,
) -> Result<PlatformTextRaster, EguiTextSurfaceError> {
    record_metrics(metrics, rasterizer, label, &style.font, scale_factor)?;
    let base_style = base_span_style(style);
    let request = PlatformTextRasterRequest {
        spans: UiTextSpan::emoji_marked_spans(label, base_style),
        font: style.font.clone(),
        fallback_color_rgba: style.fallback_color_rgba,
        line_height_px: style.line_height_px,
        max_width_px: None,
        scale_factor,
    };
    Ok(rasterizer.rasterize(&request)?)
}

pub(super) fn record_metrics(
    metrics: &SharedTextMetrics,
    rasterizer: &mut PlatformTextRasterizer,
    text: &str,
    font: &crate::theme::FontToken,
    scale_factor: f32,
) -> Result<crate::text_raster::PlatformTextMetrics, EguiTextSurfaceError> {
    metrics
        .borrow_mut()
        .measure_text(
            rasterizer,
            &PlatformTextMetricsRequest::from_text(
                if text.is_empty() { " " } else { text },
                font.clone(),
                scale_factor,
            ),
        )
        .map_err(Into::into)
}

pub(super) fn surface_spans(
    surface: &TextSurface,
    style: &TextSurfaceRasterStyle,
) -> Vec<UiTextSpan> {
    let source = &surface.state().text_area.value;
    if source.is_empty() && surface.state().text_area.composition.is_none() {
        return UiTextSpan::emoji_marked_spans(" ", base_span_style(style));
    }
    let original = &surface.props().spans;
    let original_text = original
        .iter()
        .map(|span| span.text.as_str())
        .collect::<String>();
    if surface.state().text_area.composition.is_none() && original_text == *source {
        return original.clone();
    }
    UiTextSpan::emoji_marked_spans(composed_text(surface), base_span_style(style))
}

pub(super) fn composed_text(surface: &TextSurface) -> String {
    let state = &surface.state().text_area;
    let Some(composition) = state.composition.as_ref() else {
        return state.value.clone();
    };
    let start = state.selection.start.min(state.value.len());
    let end = state.selection.end.min(state.value.len());
    let (start, end) = if start <= end {
        (start, end)
    } else {
        (end, start)
    };
    let Some(before) = state.value.get(..start) else {
        return state.value.clone();
    };
    let Some(after) = state.value.get(end..) else {
        return state.value.clone();
    };
    format!("{before}{}{after}", composition.preedit)
}

pub(super) fn base_span_style(style: &TextSurfaceRasterStyle) -> UiTextSpanStyle {
    UiTextSpanStyle {
        monospace: matches!(style.font.family, FontFamily::Monospace),
        color_rgba: style.fallback_color_rgba,
        ..UiTextSpanStyle::default()
    }
}
