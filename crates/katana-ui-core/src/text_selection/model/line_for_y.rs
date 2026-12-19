use super::{Range, UiTextGlyphBox, UiTextLineBox, UiTextSelectionModel};

impl UiTextSelectionModel {
    pub(super) fn line_for_y(&self, y: i32) -> Option<&UiTextLineBox> {
        self.lines.iter().find(|line| {
            line.glyphs.first().is_some_and(|first| {
                y >= first.bounds.y && y <= first.bounds.y + first.bounds.height as i32
            })
        })
    }

    pub(super) fn all_glyphs(&self) -> impl Iterator<Item = &UiTextGlyphBox> {
        self.lines.iter().flat_map(|line| line.glyphs.iter())
    }

    pub(super) fn byte_range_for_grapheme_range(&self, range: Range<usize>) -> (usize, usize) {
        let mut byte_start = self.text.len();
        let mut byte_end = self.text.len();
        for glyph in self.all_glyphs() {
            if glyph.grapheme_index == range.start {
                byte_start = glyph.byte_range.start;
            }
            if glyph.grapheme_index + 1 == range.end {
                byte_end = glyph.byte_range.end;
            }
        }
        if range.start == range.end {
            byte_start = self
                .all_glyphs()
                .find(|glyph| glyph.grapheme_index == range.start)
                .map_or(self.text.len(), |glyph| glyph.byte_range.start);
            byte_end = byte_start;
        }
        (
            byte_start.min(self.text.len()),
            byte_end.min(self.text.len()),
        )
    }
}
