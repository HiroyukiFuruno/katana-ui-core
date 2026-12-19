use super::{
    Align, Attrs, BorrowedWithFontSystem, Buffer, FALLBACK_LAYOUT_WIDTH, FontSystem,
    MIN_FONT_SIZE_PX, Measurement, Metrics, OPAQUE_COLOR_CHANNEL, PlatformColorEmojiFaceRecord,
    PlatformTextMetrics, PlatformTextMetricsRequest, PlatformTextRasterError, RGBA_CHANNEL_COUNT,
    ResolvedTextFaces, Shaping, TextLayoutRasterizer, UiTextSpan, Wrap, attrs_for_span,
    collect_face_line_heights, collect_grapheme_advances, validate_metrics_request,
};

impl TextLayoutRasterizer {
    pub(crate) fn measure(
        font_system: &mut FontSystem,
        request: &PlatformTextMetricsRequest,
        emoji_face: &PlatformColorEmojiFaceRecord,
        text_faces: &ResolvedTextFaces,
    ) -> Result<PlatformTextMetrics, PlatformTextRasterError> {
        validate_metrics_request(request)?;
        let scale = request.normalized_scale_factor();
        let font_size_px = request.font.size.max(MIN_FONT_SIZE_PX);
        let requested_line_height = font_size_px * scale;
        let font_db = font_system.db().clone();
        let metrics = Metrics::new(font_size_px * scale, font_size_px * scale);
        let mut buffer = Buffer::new(font_system, metrics);
        let mut buffer = buffer.borrow_with(font_system);
        buffer.set_wrap(Wrap::None);
        buffer.set_size(Some(FALLBACK_LAYOUT_WIDTH * scale), None);
        let spans = [UiTextSpan::plain(request.text.clone())];
        let rich_text = spans
            .iter()
            .map(|span| {
                attrs_for_span(
                    &request.font,
                    span,
                    [OPAQUE_COLOR_CHANNEL; RGBA_CHANNEL_COUNT],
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
            Some(Align::Left),
        );
        let (ascent, descent, baseline, glyph_metrics, advance_px, grapheme_advances) =
            collect_measurement(&mut buffer, &request.text)?;
        let font_line_height = collect_face_line_heights(&font_db, glyph_metrics)?
            .into_iter()
            .fold(0.0_f32, f32::max);
        let line_height = requested_line_height
            .max(ascent + descent)
            .max(font_line_height);
        Ok(PlatformTextMetrics {
            text: request.text.clone(),
            font_size_px,
            scale_factor: scale,
            ascent_px: ascent / scale,
            descent_px: descent / scale,
            baseline_px: baseline / scale,
            line_height_px: line_height / scale,
            advance_px,
            grapheme_advances,
        })
    }
}

pub(super) fn collect_measurement(
    buffer: &mut BorrowedWithFontSystem<'_, Buffer>,
    text: &str,
) -> Result<Measurement, PlatformTextRasterError> {
    let line = buffer
        .line_layout(0)
        .and_then(|lines| lines.first())
        .ok_or(PlatformTextRasterError::EmptyText)?;
    let (ascent, descent) = (line.max_ascent, line.max_descent);
    let run = buffer
        .layout_runs()
        .next()
        .ok_or(PlatformTextRasterError::EmptyText)?;
    let baseline = run.line_y;
    let glyph_metrics = run
        .glyphs
        .iter()
        .map(|glyph| (glyph.font_id, glyph.font_size))
        .collect();
    let advance_px = buffer.layout_runs().map(|run| run.line_w).sum();
    let grapheme_advances = collect_grapheme_advances(buffer, text);
    Ok((
        ascent,
        descent,
        baseline,
        glyph_metrics,
        advance_px,
        grapheme_advances,
    ))
}
