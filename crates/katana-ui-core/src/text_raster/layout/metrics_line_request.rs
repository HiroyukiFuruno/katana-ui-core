use super::{
    Align, Attrs, Buffer, FALLBACK_LAYOUT_HEIGHT, FALLBACK_LAYOUT_WIDTH, FontSystem, LayoutRaster,
    MAX_LAYOUT_WIDTH, MIN_FONT_SIZE_PX, Metrics, PlatformColorEmojiFaceRecord,
    PlatformTextLineMetrics, PlatformTextMetricsRequest, PlatformTextRasterError,
    PlatformTextRasterRequest, ResolvedTextFaces, Shaping, SwashCache, TextLayoutRasterizer, Wrap,
    attrs_for_span, collect_grapheme_bounds, collect_pixels, normalized_runs, raster_extent,
};

impl TextLayoutRasterizer {
    pub(crate) fn line_metrics(
        font_system: &mut FontSystem,
        request: &PlatformTextRasterRequest,
        emoji_face: &PlatformColorEmojiFaceRecord,
        text_faces: &ResolvedTextFaces,
    ) -> Result<PlatformTextLineMetrics, PlatformTextRasterError> {
        validate_line_metrics_request(request)?;
        let scale = request.normalized_scale_factor();
        let metrics = Metrics::new(
            request.font.size.max(MIN_FONT_SIZE_PX) * scale,
            request.normalized_line_height() * scale,
        );
        let mut buffer = Buffer::new(font_system, metrics);
        let mut buffer = buffer.borrow_with(font_system);
        buffer.set_wrap(Wrap::Word);
        buffer.set_size(
            Some(request.normalized_max_width(FALLBACK_LAYOUT_WIDTH, MAX_LAYOUT_WIDTH) * scale),
            Some(FALLBACK_LAYOUT_HEIGHT * scale),
        );
        let runs = normalized_runs(&request.spans);
        let rich_text = runs
            .iter()
            .map(|span| {
                attrs_for_span(
                    &request.font,
                    span,
                    request.fallback_color_rgba,
                    emoji_face,
                    text_faces,
                )
                .map(|attrs| (span.text.as_str(), attrs))
            })
            .collect::<Result<Vec<_>, _>>()?;
        buffer.set_rich_text(
            rich_text,
            &Attrs::new(),
            Shaping::Advanced,
            raster_alignment(request),
        );
        buffer
            .line_layout(0)
            .and_then(|lines| lines.first())
            .ok_or(PlatformTextRasterError::EmptyText)?;
        let line_y = {
            let run = buffer
                .layout_runs()
                .next()
                .ok_or(PlatformTextRasterError::EmptyText)?;
            run.line_y
        };
        Ok(PlatformTextLineMetrics {
            baseline_from_raster_origin_px: line_y / scale,
            line_box_height_px: request.normalized_line_height(),
        })
    }

    pub(crate) fn rasterize(
        font_system: &mut FontSystem,
        swash_cache: &mut SwashCache,
        request: &PlatformTextRasterRequest,
        emoji_face: &PlatformColorEmojiFaceRecord,
        text_faces: &ResolvedTextFaces,
    ) -> Result<LayoutRaster, PlatformTextRasterError> {
        let scale = request.normalized_scale_factor();
        let metrics = Metrics::new(
            request.font.size.max(MIN_FONT_SIZE_PX) * scale,
            request.normalized_line_height() * scale,
        );
        let mut buffer = Buffer::new(font_system, metrics);
        let mut buffer = buffer.borrow_with(font_system);
        buffer.set_wrap(Wrap::Word);
        buffer.set_size(
            Some(request.normalized_max_width(FALLBACK_LAYOUT_WIDTH, MAX_LAYOUT_WIDTH) * scale),
            None,
        );
        let runs = normalized_runs(&request.spans);
        let rich_text = runs
            .iter()
            .map(|span| {
                attrs_for_span(
                    &request.font,
                    span,
                    request.fallback_color_rgba,
                    emoji_face,
                    text_faces,
                )
                .map(|attrs| (span.text.as_str(), attrs))
            })
            .collect::<Result<Vec<_>, _>>();
        let rich_text = rich_text?;
        buffer.set_rich_text(
            rich_text,
            &Attrs::new(),
            Shaping::Advanced,
            raster_alignment(request),
        );
        let source_text = request.text();
        let grapheme_bounds = collect_grapheme_bounds(&mut buffer, &source_text, scale);
        let (width, height) = raster_extent(&grapheme_bounds, scale)?;
        let rgba_pixels = collect_pixels(&mut buffer, swash_cache, width, height);
        Ok(LayoutRaster {
            width,
            height,
            rgba_pixels,
            grapheme_bounds,
        })
    }
}

pub(super) fn validate_line_metrics_request(
    request: &PlatformTextRasterRequest,
) -> Result<(), PlatformTextRasterError> {
    if request.spans.iter().all(|span| span.text.is_empty()) {
        return Err(PlatformTextRasterError::EmptyText);
    }
    if !request.scale_factor.is_finite() || !request.font.size.is_finite() {
        return Err(PlatformTextRasterError::NonFiniteLayoutExtent);
    }
    Ok(())
}

pub(super) fn validate_metrics_request(
    request: &PlatformTextMetricsRequest,
) -> Result<(), PlatformTextRasterError> {
    if request.text.is_empty() {
        return Err(PlatformTextRasterError::EmptyText);
    }
    if !request.scale_factor.is_finite() || !request.font.size.is_finite() {
        return Err(PlatformTextRasterError::NonFiniteLayoutExtent);
    }
    Ok(())
}

pub(super) fn raster_alignment(request: &PlatformTextRasterRequest) -> Option<Align> {
    /* WHY: 幅未指定のRTLを内部buffer右端へ寄せず、外側のbidi配置へローカルboundsを渡す。 */
    request.max_width_px.is_none().then_some(Align::Left)
}
