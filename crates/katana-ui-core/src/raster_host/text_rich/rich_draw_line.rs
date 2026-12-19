#[cfg(test)]
use super::RichTextStyle;
use super::{
    Canvas, RichTextBidiContext, RichTextDrawRequest, RichTextLineSpan, TextRenderer,
    default_line_height,
};

impl TextRenderer {
    #[cfg(test)]
    pub(crate) fn draw_rich_line_signed(
        &self,
        canvas: &mut Canvas,
        spans: &[RichTextLineSpan],
        x: isize,
        y: usize,
    ) {
        self.draw_rich_line_signed_with_optional_bidi_context(canvas, spans, None, x, y, None);
    }

    pub(crate) fn draw_rich_line_signed_with_resolved_direction(
        &self,
        canvas: &mut Canvas,
        spans: &[RichTextLineSpan],
        x: isize,
        y: usize,
        resolved_rtl: Option<bool>,
    ) {
        self.draw_rich_line_signed_with_optional_bidi_context(
            canvas,
            spans,
            None,
            x,
            y,
            resolved_rtl,
        );
    }

    pub(super) fn draw_rich_line_signed_with_optional_bidi_context(
        &self,
        canvas: &mut Canvas,
        spans: &[RichTextLineSpan],
        bidi_context: Option<&RichTextBidiContext>,
        x: isize,
        y: usize,
        resolved_rtl: Option<bool>,
    ) {
        let raster_vertical_scale = spans
            .iter()
            .map(|span| span.style.raster_vertical_scale)
            .fold(1.0_f32, f32::max);
        let font = self.font_with_size(
            spans
                .first()
                .map(|span| span.style.size)
                .unwrap_or(self.font.size),
        );
        let line_height_px = spans
            .iter()
            .map(|span| default_line_height(span.style.size))
            .fold(default_line_height(font.size), f32::max);
        self.draw_rich_request(
            canvas,
            spans,
            bidi_context,
            RichTextDrawRequest {
                x,
                paint_origin_y: y as f32,
                text_run_origin_y: y as f32,
                scale_factor: canvas.scale_factor(),
                raster_vertical_scale,
                font,
                line_height_px,
                resolved_rtl,
            },
        );
    }

    #[cfg(test)]
    pub(crate) fn measure_width_rich_with_bidi_context(
        &self,
        text: &str,
        style: RichTextStyle,
        bidi_context: &RichTextBidiContext,
    ) -> usize {
        let span = self.rich_line_span(text, style);
        let spans = Self::rich_raster_spans(&[span], Some(bidi_context));
        self.rasterize(
            spans,
            self.font_with_size(style.size),
            1.0,
            default_line_height(style.size),
        )
        .map_or_else(
            || self.measure_width_rich(text, style),
            |raster| {
                super::super::text_runtime_paint::text_run_selection_width(
                    text,
                    &raster,
                    bidi_context.prefix.len(),
                )
            },
        )
    }
}
