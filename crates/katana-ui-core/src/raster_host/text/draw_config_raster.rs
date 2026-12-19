use super::{
    Canvas, PlatformFontCatalogFingerprint, PlatformTextFaceSelection, PlatformTextRasterConfig,
    PlatformTextRasterizer, RichTextStyle, TextRenderer, UiCoreFacade, default_line_height,
    resolve_font, ui_span,
};

impl TextRenderer {
    pub fn load(facade: &UiCoreFacade, role: &str) -> Self {
        Self::load_with_text_raster_config(
            facade,
            role,
            PlatformTextRasterConfig::default(),
            PlatformTextFaceSelection::System,
        )
    }

    pub fn load_with_text_raster_config(
        facade: &UiCoreFacade,
        role: &str,
        text_raster_config: PlatformTextRasterConfig,
        face_selection: PlatformTextFaceSelection,
    ) -> Self {
        let font = resolve_font(facade, role);
        Self {
            rasterizer: std::cell::RefCell::new(PlatformTextRasterizer::new_with_face_selection(
                text_raster_config,
                face_selection,
            )),
            font,
            independent_raster_config: false,
        }
    }

    pub(in super::super) fn with_raster_config(
        mut self,
        config: PlatformTextRasterConfig,
        face_selection: PlatformTextFaceSelection,
    ) -> Self {
        self.independent_raster_config = true;
        self.rasterizer = std::cell::RefCell::new(PlatformTextRasterizer::new_with_face_selection(
            config,
            face_selection,
        ));
        self
    }

    pub(in super::super) fn has_independent_raster_config(&self) -> bool {
        self.independent_raster_config
    }

    #[cfg(feature = "raster-host")]
    pub(in crate::raster_host) fn layout_identity(
        &self,
    ) -> (PlatformFontCatalogFingerprint, PlatformTextFaceSelection) {
        self.rasterizer.borrow().layout_identity()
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

    pub(super) fn draw_layout(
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

    pub(super) fn draw_layout_with_line_height(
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
            y as f32,
            y as f32,
            scale_factor,
            style.raster_vertical_scale,
            self.font_with_size(style.size),
            line_height_px,
        );
    }
}
