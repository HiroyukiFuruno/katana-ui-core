use super::{
    UI_FONT_SIZE, UI_HIGHLIGHT_HEIGHT, UI_LINE_HEIGHT, UI_TOP_MARGIN, UiTreeTextMetrics,
    scale_usize, strikethrough_offset, underline_offset,
};

impl UiTreeTextMetrics {
    pub(super) fn scale_document_font(&mut self, scale: f32) {
        if !scale.is_finite() || scale <= 0.0 {
            return;
        }
        self.font_size *= scale;
        self.line_height = scale_usize(self.line_height, scale);
        self.top_margin = scale_usize(self.top_margin, scale);
        self.background_height = scale_usize(self.background_height, scale);
        self.highlight_height = self.line_height.saturating_sub(self.top_margin);
        self.underline_offset = underline_offset(self.font_size);
        self.strikethrough_offset = strikethrough_offset(self.font_size);
    }

    pub(super) const fn document(font_size: f32, line_height: usize, top_margin: usize) -> Self {
        Self {
            font_size,
            line_height,
            top_margin,
            background_height: line_height,
            highlight_height: line_height.saturating_sub(top_margin),
            underline_offset: underline_offset(font_size),
            strikethrough_offset: strikethrough_offset(font_size),
            raster_vertical_scale: 1.0,
        }
    }

    pub(super) const fn ui() -> Self {
        Self {
            font_size: UI_FONT_SIZE,
            line_height: UI_LINE_HEIGHT,
            top_margin: UI_TOP_MARGIN,
            background_height: UI_LINE_HEIGHT,
            highlight_height: UI_HIGHLIGHT_HEIGHT,
            underline_offset: underline_offset(UI_FONT_SIZE),
            strikethrough_offset: strikethrough_offset(UI_FONT_SIZE),
            raster_vertical_scale: 1.0,
        }
    }
}
