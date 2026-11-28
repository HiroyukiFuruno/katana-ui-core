impl TextRenderer {
    pub fn load(facade: &UiCoreFacade, role: &str) -> Self {
        let font = resolve_font(facade, role);
        Self {
            rasterizer: std::cell::RefCell::new(PlatformTextRasterizer::new(
                PlatformTextRasterConfig::default(),
            )),
            font,
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, text: &str, x: usize, y: usize, size: f32, color: u32) {
        self.draw_signed(canvas, text, x as isize, y, size, color);
    }

    pub(crate) fn draw_signed(
        &self,
        canvas: &mut Canvas,
        text: &str,
        x: isize,
        y: usize,
        size: f32,
        color: u32,
    ) {
        self.draw_layout(
            canvas,
            text,
            x,
            y,
            RichTextStyle::new(size, color),
            false,
            canvas.scale_factor(),
        );
    }

    pub(crate) fn draw_signed_styled(
        &self,
        canvas: &mut Canvas,
        text: &str,
        x: isize,
        y: usize,
        style: RichTextStyle,
    ) {
        self.draw_layout_with_line_height(
            canvas,
            text,
            x,
            y,
            style,
            canvas.scale_factor(),
            default_line_height(style.size),
        );
    }

    pub fn draw_emoji(
        &self,
        canvas: &mut Canvas,
        text: &str,
        x: usize,
        y: usize,
        size: f32,
        color: u32,
    ) {
        self.draw_layout(
            canvas,
            text,
            x as isize,
            y,
            RichTextStyle::new(size, color),
            true,
            canvas.scale_factor(),
        );
    }

    pub(crate) fn draw_rich_line_signed(
        &self,
        canvas: &mut Canvas,
        spans: &[RichTextLineSpan],
        x: isize,
        y: usize,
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
        let spans = spans
            .iter()
            .map(|span| ui_span(&span.text, span.style))
            .collect();
        self.draw_request(
            canvas,
            spans,
            x,
            y,
            canvas.scale_factor(),
            raster_vertical_scale,
            font,
            line_height_px,
        );
    }

    pub(crate) fn draw_centered(
        &self,
        canvas: &mut Canvas,
        text: &str,
        x: usize,
        vertical_box: TextVerticalBox,
        size: f32,
        color: u32,
    ) {
        self.draw_layout_with_line_height(
            canvas,
            text,
            x as isize,
            vertical_box.y,
            RichTextStyle::new(size, color),
            canvas.scale_factor(),
            vertical_box.height,
        );
    }

    pub(crate) fn draw_in_box(
        &self,
        canvas: &mut Canvas,
        text: &str,
        text_box: TextBox,
        size: f32,
        color: u32,
    ) {
        let origin = self.origin_in_box(text, text_box, size);
        self.draw_layout_with_line_height(
            canvas,
            text,
            origin.x as isize,
            origin.y,
            RichTextStyle::new(size, color),
            canvas.scale_factor(),
            text_box.height as f32,
        );
    }

    pub fn measure_width(&self, text: &str, size: f32) -> usize {
        self.measure_width_with_emoji(text, size, false)
    }

    pub fn measure_emoji_width(&self, text: &str, size: f32) -> usize {
        self.measure_width_with_emoji(text, size, true)
    }

    pub(crate) fn measure_width_rich(&self, text: &str, style: RichTextStyle) -> usize {
        self.measure_request(vec![ui_span(text, style)], style.size, 1.0)
    }
}
