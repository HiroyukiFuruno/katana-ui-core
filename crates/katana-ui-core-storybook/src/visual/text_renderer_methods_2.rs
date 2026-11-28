impl TextRenderer {
    fn measure_width_with_emoji(&self, text: &str, size: f32, emoji: bool) -> usize {
        self.measure_request(
            vec![ui_span(text, RichTextStyle::new(size, 0).emoji(emoji))],
            size,
            1.0,
        )
    }

    #[cfg(test)]
    pub(crate) fn origin_in_box_for_test(
        &self,
        text: &str,
        text_box: TextBox,
        size: f32,
    ) -> TextOrigin {
        self.origin_in_box(text, text_box, size)
    }

    #[cfg(test)]
    #[must_use]
    pub(crate) fn font_family(&self) -> FontFamily {
        self.font.family
    }

    #[cfg(test)]
    #[must_use]
    pub(crate) fn cache_stats(&self) -> TextCacheStats {
        let stats = self.rasterizer.borrow().stats();
        TextCacheStats {
            entries: stats.cache_entries,
            raster_misses: stats.cache_misses,
            font_database_loads: stats.font_database_loads,
        }
    }

    fn draw_layout(
        &self,
        canvas: &mut Canvas,
        text: &str,
        x: isize,
        y: usize,
        style: RichTextStyle,
        emoji: bool,
        scale_factor: f32,
    ) {
        self.draw_layout_with_line_height(
            canvas,
            text,
            x,
            y,
            style.emoji(emoji),
            scale_factor,
            default_line_height(style.size),
        );
    }

    fn draw_layout_with_line_height(
        &self,
        canvas: &mut Canvas,
        text: &str,
        x: isize,
        y: usize,
        style: RichTextStyle,
        scale_factor: f32,
        line_height_px: f32,
    ) {
        self.draw_request(
            canvas,
            vec![ui_span(text, style)],
            x,
            y,
            scale_factor,
            style.raster_vertical_scale,
            self.font_with_size(style.size),
            line_height_px,
        );
    }

    fn draw_request(
        &self,
        canvas: &mut Canvas,
        spans: Vec<UiTextSpan>,
        x: isize,
        y: usize,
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
        draw_raster(canvas, &raster, x, y, scale_factor, raster_vertical_scale);
        record_runtime_text_run(canvas, &text, &raster, x, y);
    }

    fn measure_request(&self, spans: Vec<UiTextSpan>, size: f32, scale_factor: f32) -> usize {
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

    fn rasterize(
        &self,
        spans: Vec<UiTextSpan>,
        font: FontToken,
        scale_factor: f32,
        line_height_px: f32,
    ) -> Option<PlatformTextRaster> {
        let mut request = PlatformTextRasterRequest::from_text(" ", font, TRANSPARENT_RGBA);
        request.spans = spans;
        request.line_height_px = line_height_px;
        request.scale_factor = normalized_scale_factor(scale_factor);
        self.rasterizer.borrow_mut().rasterize(&request).ok()
    }

    fn font_with_size(&self, size: f32) -> FontToken {
        let mut font = self.font.clone();
        font.weight = font.weight.max(REGULAR_WEIGHT);
        font.size = size.max(1.0);
        font
    }

    pub(crate) fn rich_line_span(
        &self,
        text: impl Into<String>,
        style: RichTextStyle,
    ) -> RichTextLineSpan {
        RichTextLineSpan {
            text: text.into(),
            style,
        }
    }

    fn origin_in_box(&self, text: &str, text_box: TextBox, size: f32) -> TextOrigin {
        let width = self.measure_width(text, size);
        let x = match text_box.horizontal_align {
            TextHorizontalAlign::Start => text_box.x,
            TextHorizontalAlign::Center => text_box.x + text_box.width.saturating_sub(width) / 2,
        };
        let y = match text_box.vertical_align {
            TextVerticalAlign::Top => text_box.y,
            TextVerticalAlign::Center => text_box.y,
        };
        TextOrigin { x, y }
    }
}
