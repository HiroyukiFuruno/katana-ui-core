use super::{
    LayoutRect, SelectableTextRun, UiRect, UiTextGlyphBox, UiTextLineBox, UiTextSelectionModel,
    UnicodeSegmentation,
};

impl SelectableTextRun {
    #[must_use]
    pub(in super::super) fn with_glyph_positions_in_logical_line_with_bidi_direction_and_separator(
        text: &str,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        glyph_positions: &[(usize, usize)],
        logical_line: Option<u64>,
        resolved_bidi_rtl: Option<bool>,
        separator_before: &str,
    ) -> Self {
        let mut glyphs = Vec::new();
        let mut byte_offset = 0usize;
        let mut fallback_x = 0usize;
        for (index, grapheme) in text.graphemes(true).enumerate() {
            let byte_start = byte_offset;
            byte_offset += grapheme.len();
            let (glyph_offset, glyph_width) = glyph_positions
                .get(index)
                .copied()
                .unwrap_or((fallback_x, 1));
            fallback_x = fallback_x.max(glyph_offset.saturating_add(glyph_width.max(1)));
            glyphs.push(
                UiTextGlyphBox::new(
                    index,
                    byte_start..byte_offset,
                    UiRect::new(
                        x.saturating_add(glyph_offset) as i32,
                        y as i32,
                        glyph_width.max(1) as u32,
                        height.max(1) as u32,
                    ),
                    y as i32 + height.max(1) as i32,
                )
                .with_text(grapheme),
            );
        }
        let lines = vec![UiTextLineBox::new(0..text.len(), glyphs)];
        let model = match resolved_bidi_rtl {
            Some(direction) => {
                UiTextSelectionModel::with_resolved_bidi_direction(text, lines, direction)
            }
            None => UiTextSelectionModel::new(text, lines),
        };
        Self {
            text: text.to_string(),
            rect: LayoutRect::new(x, y, width, height),
            model,
            logical_line,
            visual_line: None,
            separator_before: separator_before.to_owned(),
            resolved_bidi_rtl,
        }
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    #[must_use]
    pub(in crate::raster_host) fn rect(&self) -> LayoutRect {
        self.rect
    }

    #[must_use]
    pub(in crate::raster_host) const fn resolved_bidi_rtl(&self) -> Option<bool> {
        self.resolved_bidi_rtl
    }

    #[must_use]
    pub fn x(&self) -> usize {
        self.rect.x
    }

    #[must_use]
    pub fn y(&self) -> usize {
        self.rect.y
    }

    #[must_use]
    pub fn width(&self) -> usize {
        self.rect.width
    }

    #[must_use]
    pub fn height(&self) -> usize {
        self.rect.height
    }

    #[must_use]
    pub fn right(&self) -> usize {
        self.rect.right()
    }

    #[must_use]
    pub fn bottom(&self) -> usize {
        self.rect.bottom()
    }

    #[must_use]
    pub(in crate::raster_host) fn model(&self) -> &UiTextSelectionModel {
        &self.model
    }

    #[must_use]
    pub(in crate::raster_host) fn separator_before(&self) -> &str {
        &self.separator_before
    }
}
