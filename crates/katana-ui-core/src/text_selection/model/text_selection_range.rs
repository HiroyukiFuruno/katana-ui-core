use super::{
    Range, UiRect, UiTextGlyphBox, UiTextLineBox, UiTextPasteResult, UiTextSelectionModel,
    UiTextSelectionRange, UnicodeSegmentation,
};

impl PartialEq for UiTextSelectionModel {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
            && self.lines == other.lines
            && self.resolved_bidi_rtl == other.resolved_bidi_rtl
    }
}

impl Eq for UiTextSelectionModel {}

impl UiTextSelectionModel {
    #[must_use]
    pub fn new(text: impl Into<String>, lines: Vec<UiTextLineBox>) -> Self {
        Self {
            text: text.into(),
            lines,
            resolved_bidi_rtl: None,
        }
    }

    #[must_use]
    #[cfg(feature = "raster-host")]
    pub(crate) fn with_resolved_bidi_direction(
        text: impl Into<String>,
        lines: Vec<UiTextLineBox>,
        resolved_bidi_rtl: bool,
    ) -> Self {
        Self {
            text: text.into(),
            lines,
            resolved_bidi_rtl: Some(resolved_bidi_rtl),
        }
    }

    #[must_use]
    pub fn from_monospace_text(
        text: impl Into<String>,
        origin_x: i32,
        origin_y: i32,
        char_width: u32,
        line_height: u32,
    ) -> Self {
        let text = text.into();
        let mut byte_offset = 0usize;
        let mut grapheme_index = 0usize;
        let mut lines = Vec::new();
        for (line_index, line) in text.split('\n').enumerate() {
            let line_start = byte_offset;
            let mut glyphs = Vec::new();
            let mut x = origin_x;
            for grapheme in line.graphemes(true) {
                let byte_start = byte_offset;
                byte_offset += grapheme.len();
                glyphs.push(
                    UiTextGlyphBox::new(
                        grapheme_index,
                        byte_start..byte_offset,
                        UiRect::new(
                            x,
                            origin_y + (line_index as i32 * line_height as i32),
                            char_width,
                            line_height,
                        ),
                        origin_y + ((line_index + 1) as i32 * line_height as i32),
                    )
                    .with_text(grapheme),
                );
                grapheme_index += 1;
                x += char_width as i32;
            }
            lines.push(UiTextLineBox::new(line_start..byte_offset, glyphs));
            byte_offset = byte_offset.saturating_add(1);
        }
        Self::new(text, lines)
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    #[must_use]
    pub fn point_to_caret(&self, x: i32, y: i32) -> usize {
        self.point_to_caret_position(x, y).position
    }

    #[must_use]
    pub fn drag_range(&self, start: (i32, i32), end: (i32, i32)) -> UiTextSelectionRange {
        UiTextSelectionRange::new(
            self.point_to_caret(start.0, start.1),
            self.point_to_caret(end.0, end.1),
        )
    }

    #[must_use]
    pub fn highlight_rects(&self, selection: UiTextSelectionRange) -> Vec<UiRect> {
        if selection.is_collapsed() {
            return Vec::new();
        }
        let range = selection.ordered();
        self.glyphs_in_range(range)
            .map(|glyph| glyph.bounds)
            .collect()
    }

    #[must_use]
    pub fn selected_text(&self, selection: UiTextSelectionRange) -> String {
        if selection.is_collapsed() {
            return String::new();
        }
        let range = selection.ordered();
        self.glyphs_in_range(range)
            .map(|glyph| {
                if glyph.text.is_empty() {
                    self.text
                        .get(glyph.byte_range.clone())
                        .unwrap_or_default()
                        .to_string()
                } else {
                    glyph.text.clone()
                }
            })
            .collect()
    }

    #[must_use]
    pub fn replace_selection(
        &self,
        selection: UiTextSelectionRange,
        replacement: &str,
    ) -> UiTextPasteResult {
        let range = selection.ordered();
        let (byte_start, byte_end) = self.byte_range_for_grapheme_range(range.clone());
        let mut text = self.text.clone();
        text.replace_range(byte_start..byte_end, replacement);
        let inserted_graphemes = replacement.graphemes(true).count();
        let caret = range.start.saturating_add(inserted_graphemes);
        UiTextPasteResult {
            text,
            selection: UiTextSelectionRange::caret(caret),
        }
    }

    #[must_use]
    pub(crate) fn replace_grapheme_range(
        value: &str,
        selection: UiTextSelectionRange,
        replacement: &str,
    ) -> UiTextPasteResult {
        Self::from_monospace_text(value, 0, 0, 1, 1).replace_selection(selection, replacement)
    }

    pub(super) fn glyphs_in_range(
        &self,
        range: Range<usize>,
    ) -> impl Iterator<Item = &UiTextGlyphBox> {
        self.all_glyphs()
            .filter(move |glyph| range.contains(&glyph.grapheme_index))
    }
}
