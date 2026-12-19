use super::{LayoutRect, SelectableTextRun, UiTextSelectionModel, UnicodeSegmentation};

impl SelectableTextRun {
    #[must_use]
    pub(in super::super) fn new(
        text: &str,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
    ) -> Self {
        Self::new_in_logical_line(text, x, y, width, height, None)
    }

    #[must_use]
    pub(in super::super) fn new_in_logical_line(
        text: &str,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        logical_line: Option<u64>,
    ) -> Self {
        Self::new_in_logical_line_with_separator(text, x, y, width, height, logical_line, "")
    }

    #[must_use]
    pub(in super::super) fn new_in_logical_line_with_separator(
        text: &str,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        logical_line: Option<u64>,
        separator_before: &str,
    ) -> Self {
        let grapheme_count = text.graphemes(true).count().max(1);
        let glyph_width = (width.max(1) / grapheme_count).max(1) as u32;
        let model = UiTextSelectionModel::from_monospace_text(
            text,
            x as i32,
            y as i32,
            glyph_width,
            height.max(1) as u32,
        );
        Self {
            text: text.to_string(),
            rect: LayoutRect::new(x, y, width, height),
            model,
            logical_line,
            visual_line: None,
            separator_before: separator_before.to_owned(),
            resolved_bidi_rtl: None,
        }
    }

    #[must_use]
    #[cfg(test)]
    pub(in super::super) fn with_glyph_widths(
        text: &str,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        glyph_widths: &[usize],
    ) -> Self {
        Self::with_glyph_widths_in_logical_line(text, x, y, width, height, glyph_widths, None)
    }

    #[must_use]
    #[cfg(test)]
    pub(in super::super) fn with_glyph_widths_in_logical_line(
        text: &str,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        glyph_widths: &[usize],
        logical_line: Option<u64>,
    ) -> Self {
        let mut glyph_x = 0usize;
        let glyph_positions = glyph_widths
            .iter()
            .map(|width| {
                let position = (glyph_x, (*width).max(1));
                glyph_x = glyph_x.saturating_add(position.1);
                position
            })
            .collect::<Vec<_>>();
        Self::with_glyph_positions_in_logical_line(
            text,
            x,
            y,
            width,
            height,
            &glyph_positions,
            logical_line,
        )
    }

    #[must_use]
    #[cfg(test)]
    pub(in super::super) fn with_glyph_positions(
        text: &str,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        glyph_positions: &[(usize, usize)],
    ) -> Self {
        Self::with_glyph_positions_in_logical_line(text, x, y, width, height, glyph_positions, None)
    }

    #[must_use]
    #[cfg(test)]
    pub(in super::super) fn with_glyph_positions_in_logical_line(
        text: &str,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        glyph_positions: &[(usize, usize)],
        logical_line: Option<u64>,
    ) -> Self {
        Self::with_glyph_positions_in_logical_line_with_bidi_direction(
            text,
            x,
            y,
            width,
            height,
            glyph_positions,
            logical_line,
            None,
        )
    }

    #[must_use]
    pub(in super::super) fn with_glyph_positions_in_logical_line_with_bidi_direction(
        text: &str,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        glyph_positions: &[(usize, usize)],
        logical_line: Option<u64>,
        resolved_bidi_rtl: Option<bool>,
    ) -> Self {
        Self::with_glyph_positions_in_logical_line_with_bidi_direction_and_separator(
            text,
            x,
            y,
            width,
            height,
            glyph_positions,
            logical_line,
            resolved_bidi_rtl,
            "",
        )
    }

    #[must_use]
    pub(in crate::raster_host) const fn logical_line(&self) -> Option<u64> {
        self.logical_line
    }
}
