use super::{
    Canvas, FontToken, LINE_HEIGHT_RATIO, PlatformTextRaster, PlatformTextRasterRequest,
    REGULAR_WEIGHT, RichTextBidiContext, RichTextDrawRequest, RichTextLineSpan, TRANSPARENT_RGBA,
    TextRenderer, UiTextSpan, draw_raster, record_runtime_text_run,
    record_runtime_text_run_with_raster_prefix, ui_span, visible_raster_width,
};

impl TextRenderer {
    pub(in super::super) fn draw_rich_request(
        &self,
        canvas: &mut Canvas,
        source_spans: &[RichTextLineSpan],
        bidi_context: Option<&RichTextBidiContext>,
        request: RichTextDrawRequest,
    ) {
        let source_text = source_spans
            .iter()
            .map(|span| span.text.as_str())
            .collect::<String>();
        let spans = Self::rich_raster_spans(source_spans, bidi_context);
        let Some(raster) = self.rasterize(
            spans,
            request.font,
            request.scale_factor,
            request.line_height_px,
        ) else {
            return;
        };
        draw_raster(
            canvas,
            &raster,
            request.x,
            request.paint_origin_y,
            request.scale_factor,
            request.raster_vertical_scale,
        );
        record_runtime_text_run_with_raster_prefix(
            canvas,
            &source_text,
            &raster,
            request.x,
            request.text_run_origin_y,
            bidi_context.map_or(0, |context| context.prefix.len()),
            request.resolved_rtl,
        );
    }

    pub(in super::super) fn rich_raster_spans(
        source_spans: &[RichTextLineSpan],
        bidi_context: Option<&RichTextBidiContext>,
    ) -> Vec<UiTextSpan> {
        let mut spans = source_spans
            .iter()
            .map(|span| ui_span(&span.text, span.style))
            .collect::<Vec<_>>();
        let Some(context) = bidi_context else {
            return spans;
        };
        let Some(first) = spans.first_mut() else {
            return spans;
        };
        first.text = format!("{}{}", context.prefix, first.text);
        if let Some(last) = spans.last_mut() {
            last.text.push_str(&context.suffix);
        }
        spans
    }

    #[allow(clippy::too_many_arguments)]
    pub(in super::super) fn draw_request(
        &self,
        canvas: &mut Canvas,
        spans: Vec<UiTextSpan>,
        x: isize,
        paint_origin_y: f32,
        text_run_origin_y: f32,
        scale_factor: f32,
        raster_vertical_scale: f32,
        font: FontToken,
        line_height_px: f32,
    ) {
        let text = spans
            .iter()
            .map(|span| span.text.as_str())
            .collect::<String>();
        let Some(raster) = self.rasterize(spans, font, scale_factor, line_height_px) else {
            return;
        };
        draw_raster(
            canvas,
            &raster,
            x,
            paint_origin_y,
            scale_factor,
            raster_vertical_scale,
        );
        record_runtime_text_run(canvas, &text, &raster, x, text_run_origin_y);
    }

    pub(in super::super) fn measure_request(
        &self,
        spans: Vec<UiTextSpan>,
        size: f32,
        scale_factor: f32,
    ) -> usize {
        if spans.iter().all(|span| span.text.is_empty()) {
            return 0;
        }
        match self.rasterize(
            spans,
            self.font_with_size(size),
            scale_factor,
            default_line_height(size),
        ) {
            Some(raster) => visible_raster_width(&raster, scale_factor),
            None => size.ceil().max(1.0) as usize,
        }
    }

    pub(in super::super) fn rasterize(
        &self,
        spans: Vec<UiTextSpan>,
        font: FontToken,
        scale_factor: f32,
        line_height_px: f32,
    ) -> Option<PlatformTextRaster> {
        let mut request = PlatformTextRasterRequest::from_text(" ", font, TRANSPARENT_RGBA);
        request.spans = spans;
        request.line_height_px = line_height_px;
        request.scale_factor = Self::normalized_scale_factor(scale_factor);
        self.rasterizer.borrow_mut().rasterize(&request).ok()
    }

    pub(in super::super) fn raster_baseline(
        &self,
        spans: &[UiTextSpan],
        font: FontToken,
        line_box_height: f32,
        scale_factor: f32,
    ) -> f32 {
        let scale = Self::normalized_scale_factor(scale_factor);
        let mut request = PlatformTextRasterRequest::from_text(" ", font, TRANSPARENT_RGBA);
        request.spans = spans.to_vec();
        request.line_height_px = line_box_height;
        request.scale_factor = scale;
        self.rasterizer
            .borrow_mut()
            .measure_line_metrics(&request)
            .map(|metrics| metrics.baseline_from_raster_origin_px)
            .unwrap_or_default()
    }

    pub(in super::super) fn font_with_size(&self, size: f32) -> FontToken {
        let mut font = self.font.clone();
        font.weight = font.weight.max(REGULAR_WEIGHT);
        font.size = size.max(1.0);
        font
    }
}

pub(in super::super) fn default_line_height(size: f32) -> f32 {
    size.max(1.0) * LINE_HEIGHT_RATIO
}
