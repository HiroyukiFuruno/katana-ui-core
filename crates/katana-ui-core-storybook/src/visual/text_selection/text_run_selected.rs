use super::{
    LayoutRect, SelectableTextRun, TextSelection, UiRect, UiTextGlyphBox, UiTextLineBox,
    UiTextSelectionModel, UnicodeSegmentation, core_selection_for_run, ui_rect_to_layout,
};

impl SelectableTextRun {
    #[must_use]
    pub(in super::super) fn new(
        text: &str,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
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
        }
    }

    #[must_use]
    pub(in super::super) fn with_glyph_widths(
        text: &str,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        glyph_widths: &[usize],
    ) -> Self {
        let mut glyphs = Vec::new();
        let mut byte_offset = 0usize;
        let mut glyph_x = x as i32;
        for (index, grapheme) in text.graphemes(true).enumerate() {
            let byte_start = byte_offset;
            byte_offset += grapheme.len();
            let glyph_width = glyph_widths.get(index).copied().unwrap_or(1).max(1);
            glyphs.push(
                UiTextGlyphBox::new(
                    index,
                    byte_start..byte_offset,
                    UiRect::new(glyph_x, y as i32, glyph_width as u32, height.max(1) as u32),
                    y as i32 + height.max(1) as i32,
                )
                .with_text(grapheme),
            );
            glyph_x += glyph_width as i32;
        }
        let model =
            UiTextSelectionModel::new(text, vec![UiTextLineBox::new(0..text.len(), glyphs)]);
        Self {
            text: text.to_string(),
            rect: LayoutRect::new(x, y, width, height),
            model,
        }
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    #[must_use]
    pub(in crate::visual) fn rect(&self) -> LayoutRect {
        self.rect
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
    pub(in crate::visual) fn model(&self) -> &UiTextSelectionModel {
        &self.model
    }
}

impl TextSelection {
    #[must_use]
    pub(in crate::visual) const fn drag(start: (usize, usize), end: (usize, usize)) -> Self {
        Self { start, end }
    }

    #[must_use]
    pub(in crate::visual) const fn start(self) -> (usize, usize) {
        self.start
    }

    pub(in crate::visual) const fn end(self) -> (usize, usize) {
        self.end
    }
}

#[must_use]
pub(in crate::visual) fn selected_text_run_rects(
    runs: &[SelectableTextRun],
    selection: TextSelection,
) -> Vec<LayoutRect> {
    runs.iter()
        .filter(|run| text_run_is_selected(run, selection))
        .flat_map(|run| selected_text_run_rects_for_run(run, selection))
        .collect()
}

pub(super) fn text_run_is_selected(run: &SelectableTextRun, selection: TextSelection) -> bool {
    core_selection_for_run(run, selection).is_some()
}

pub(super) fn selected_text_run_rects_for_run(
    run: &SelectableTextRun,
    selection: TextSelection,
) -> Vec<LayoutRect> {
    let Some(selection) = core_selection_for_run(run, selection) else {
        return Vec::new();
    };
    run.model()
        .highlight_rects(selection)
        .iter()
        .map(ui_rect_to_layout)
        .collect()
}

pub(super) fn selected_text_for_run(
    run: &SelectableTextRun,
    selection: TextSelection,
) -> Option<String> {
    if selected_text_run_rects_for_run(run, selection).is_empty() {
        return None;
    }
    let selected = run
        .model()
        .selected_text(core_selection_for_run(run, selection)?);
    (!selected.is_empty()).then_some(selected)
}
