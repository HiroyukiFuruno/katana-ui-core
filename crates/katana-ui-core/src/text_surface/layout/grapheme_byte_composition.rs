use super::{
    TextSurfaceCompositionLayout, TextSurfaceGraphemeBox, TextSurfaceLayout, UiRect,
    UiTextCaretPosition, UiTextSelectionModel, UiTextSelectionRange, UnicodeSegmentation,
    composition_layout,
};

impl TextSurfaceLayout {
    #[must_use]
    pub fn new(identity: impl Into<String>, content_bounds: UiRect) -> Self {
        Self {
            identity: identity.into(),
            content_bounds,
            graphemes: Vec::new(),
            lines: Vec::new(),
            text: String::new(),
            composition: None,
            selection_model: UiTextSelectionModel::new(String::new(), Vec::new()),
        }
    }

    #[must_use]
    pub fn from_grapheme_boxes(
        identity: impl Into<String>,
        content_bounds: UiRect,
        text: impl Into<String>,
        graphemes: Vec<TextSurfaceGraphemeBox>,
    ) -> Self {
        let text = text.into();
        let lines = super::super::layout_lines::line_boxes(&text, &graphemes, content_bounds);
        let content_bounds = lines.iter().fold(content_bounds, |bounds, line| {
            Self::union(bounds, line.bounds)
        });
        let selection_model = Self::selection_model(&text, &graphemes, &lines);
        Self {
            identity: identity.into(),
            content_bounds,
            graphemes,
            lines,
            text,
            composition: None,
            selection_model,
        }
    }

    #[must_use]
    pub fn with_composition(
        mut self,
        source_start: usize,
        source_end: usize,
        preedit: impl Into<String>,
        caret_byte: usize,
    ) -> Self {
        let preedit = preedit.into();
        self.composition = composition_layout(
            &self.text,
            &self.graphemes,
            source_start,
            source_end,
            preedit,
            caret_byte,
        );
        self
    }

    #[must_use]
    pub const fn composition_model(&self) -> Option<&TextSurfaceCompositionLayout> {
        self.composition.as_ref()
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    #[must_use]
    pub fn grapheme_range_for_byte_offsets(
        &self,
        byte_start: usize,
        byte_end: usize,
    ) -> UiTextSelectionRange {
        if byte_start > byte_end {
            let ordered = self.grapheme_range_for_byte_offsets(byte_end, byte_start);
            return UiTextSelectionRange::new(ordered.focus, ordered.anchor);
        }
        if byte_start == byte_end {
            return UiTextSelectionRange::caret(self.grapheme_index_for_byte_offset(byte_start));
        }
        let start = self
            .graphemes
            .iter()
            .position(|value| value.byte_end > byte_start)
            .unwrap_or(self.graphemes.len());
        let end = self
            .graphemes
            .iter()
            .position(|value| value.byte_end >= byte_end)
            .map_or(self.graphemes.len(), |index| index.saturating_add(1));
        UiTextSelectionRange::new(start, end.max(start))
    }

    #[must_use]
    pub fn byte_offsets_for_grapheme_range(&self, range: UiTextSelectionRange) -> (usize, usize) {
        let anchor = self.byte_offset_for_grapheme_index(range.anchor);
        let focus = self.byte_offset_for_grapheme_index(range.focus);
        (anchor, focus)
    }

    #[must_use]
    pub(crate) fn caret_position_for_point(
        &self,
        point_x: i32,
        point_y: i32,
    ) -> UiTextCaretPosition {
        self.selection_model
            .point_to_caret_position(point_x, point_y)
    }

    pub(super) fn grapheme_index_for_byte_offset(&self, byte_offset: usize) -> usize {
        self.graphemes
            .iter()
            .position(|value| value.byte_start >= byte_offset)
            .or_else(|| {
                self.graphemes
                    .iter()
                    .position(|value| value.byte_end > byte_offset)
            })
            .unwrap_or(self.graphemes.len())
    }

    pub(super) fn byte_offset_for_grapheme_index(&self, grapheme_index: usize) -> usize {
        self.graphemes
            .get(grapheme_index)
            .map_or(self.text.len(), |value| value.byte_start)
    }

    pub(in super::super) fn union(left: UiRect, right: UiRect) -> UiRect {
        let x = left.x.min(right.x);
        let y = left.y.min(right.y);
        let right_edge = left
            .x
            .saturating_add(left.width as i32)
            .max(right.x.saturating_add(right.width as i32));
        let bottom_edge = left
            .y
            .saturating_add(left.height as i32)
            .max(right.y.saturating_add(right.height as i32));
        UiRect::new(
            x,
            y,
            u32::try_from(right_edge.saturating_sub(x)).unwrap_or_default(),
            u32::try_from(bottom_edge.saturating_sub(y)).unwrap_or_default(),
        )
    }
}

pub(super) fn clamp_grapheme_boundary(text: &str, byte_offset: usize) -> usize {
    text.grapheme_indices(true)
        .map(|(index, _)| index)
        .chain(std::iter::once(text.len()))
        .take_while(|index| *index <= byte_offset.min(text.len()))
        .last()
        .unwrap_or_default()
}
