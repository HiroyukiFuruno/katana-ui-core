use super::{
    TextSurfaceCompositionLayout, TextSurfaceGraphemeBox, TextSurfaceLayout, UiRect,
    UiTextCaretPosition, UiTextSelectionRange, clamp_grapheme_boundary,
};

impl TextSurfaceLayout {
    #[must_use]
    pub fn selection_rects(&self, selection: UiTextSelectionRange) -> Vec<UiRect> {
        self.selection_model.highlight_rects(selection)
    }

    #[must_use]
    pub fn caret_rect(&self, selection: UiTextSelectionRange) -> UiRect {
        self.selection_model.caret_rect(selection)
    }

    #[must_use]
    pub(crate) fn caret_rect_with_affinity(
        &self,
        selection: UiTextSelectionRange,
        affinity: Option<UiTextCaretPosition>,
    ) -> UiRect {
        self.selection_model
            .caret_rect_with_affinity(selection, affinity)
    }

    #[must_use]
    pub fn visible_graphemes(&self, viewport: UiRect) -> Vec<&TextSurfaceGraphemeBox> {
        self.graphemes
            .iter()
            .filter(|value| Self::intersects(value.bounds, viewport))
            .collect()
    }

    pub(in super::super) fn intersects(left: UiRect, right: UiRect) -> bool {
        let left_right = left.x.saturating_add(left.width as i32);
        let right_right = right.x.saturating_add(right.width as i32);
        let left_bottom = left.y.saturating_add(left.height as i32);
        let right_bottom = right.y.saturating_add(right.height as i32);
        left.x < right_right
            && right.x < left_right
            && left.y < right_bottom
            && right.y < left_bottom
    }

    #[must_use]
    pub(in super::super) fn has_logical_row(&self, logical_row: usize) -> bool {
        self.lines
            .iter()
            .any(|line| line.logical_row == logical_row)
    }
}

pub(super) fn composition_layout(
    text: &str,
    graphemes: &[TextSurfaceGraphemeBox],
    source_start: usize,
    source_end: usize,
    preedit: String,
    caret_byte: usize,
) -> Option<TextSurfaceCompositionLayout> {
    if preedit.is_empty() || source_start > source_end || source_start > text.len() {
        return None;
    }
    let preedit_end = source_start.checked_add(preedit.len())?;
    if text.get(source_start..preedit_end)? != preedit {
        return None;
    }
    let preedit_start = graphemes
        .iter()
        .position(|grapheme| grapheme.byte_start == source_start)?;
    let preedit_end_index = graphemes
        .iter()
        .position(|grapheme| grapheme.byte_end == preedit_end)
        .map(|index| index.saturating_add(1))?;
    let caret_offset = clamp_grapheme_boundary(&preedit, caret_byte);
    let caret_byte = source_start.checked_add(caret_offset)?;
    let caret_index = graphemes
        .iter()
        .position(|grapheme| grapheme.byte_start >= caret_byte)
        .unwrap_or(preedit_end_index);
    Some(TextSurfaceCompositionLayout {
        source_start,
        source_end,
        preedit,
        preedit_range: UiTextSelectionRange::new(preedit_start, preedit_end_index),
        caret_range: UiTextSelectionRange::caret(caret_index),
    })
}
