use super::{
    UI_LINK_OPEN_ACTION_ID, UiHostActionPlan, UiNode, UiTextSpan, UiTreeHitRect,
    UiTreeHostActionHit, UiTreeHostActionHitCollector, UiTreeTextMetrics, UiTreeTextRoleRenderer,
    node_cursor,
};

use crate::raster_host::ui_tree_canvas_text::is_paragraph_separator;

use crate::raster_host::ui_tree_canvas_text::text_lines::text_wrap::UiTreeTextWrap;

use crate::raster_host::ui_tree_canvas_text_line_width::{
    SpanTextRenderers, preserves_whitespace, span_visible_part_bounds,
};

#[path = "ui_tree_canvas_hit_text_link_line.rs"]
mod line;

use line::TextLinkLineContext;

#[derive(Clone, Copy)]
pub(super) struct LinkHitContext<'a> {
    pub(super) source_actions: &'a [Option<UiHostActionPlan>],
    pub(super) renderers: SpanTextRenderers<'a>,
    pub(super) metrics: UiTreeTextMetrics,
    pub(super) preserve_whitespace: bool,
    pub(super) cursor: crate::render_model::UiCursor,
    pub(super) line_y: usize,
    pub(super) line_height: usize,
    pub(super) height: usize,
}

struct SourceSpanCursor<'a> {
    spans: &'a [UiTextSpan],
    index: usize,
    offset: usize,
    preserve_whitespace: bool,
}

impl<'a> SourceSpanCursor<'a> {
    fn new(spans: &'a [UiTextSpan], preserve_whitespace: bool) -> Self {
        Self {
            spans,
            index: 0,
            offset: 0,
            preserve_whitespace,
        }
    }

    fn consume(&mut self, rendered: &UiTextSpan) -> Option<usize> {
        self.skip_normalized_whitespace(rendered.text.as_str());
        let source = self.spans.get(self.index)?;
        let source_index = self.index;
        self.offset = self.offset.saturating_add(rendered.text.len());
        if self.offset >= source.text.len() {
            self.index += 1;
            self.offset = 0;
        }
        Some(source_index)
    }

    fn skip_normalized_whitespace(&mut self, rendered: &str) {
        while let Some(source) = self.spans.get(self.index) {
            let remaining = &source.text[self.offset..];
            if remaining.is_empty() {
                self.index += 1;
                self.offset = 0;
                continue;
            }
            if remaining.starts_with(rendered) {
                return;
            }
            let Some(whitespace) = remaining
                .chars()
                .next()
                .filter(|character| character.is_whitespace())
            else {
                return;
            };
            if self.preserve_whitespace && !whitespace_prefix_has_line_break(remaining) {
                return;
            }
            self.offset += whitespace.len_utf8();
        }
    }
}

#[cfg(test)]
#[path = "ui_tree_canvas_hit_text_link_methods/tests.rs"]
mod tests;

#[cfg(test)]
mod source_cursor_tests {
    use super::{SourceSpanCursor, UiTextSpan};

    #[test]
    fn normalization_never_discards_source_text_or_preserved_indentation() {
        for (source, preserve_whitespace, expected_offset) in [
            ("prefix suffix", false, 0),
            (" suffix", true, 0),
            (" \n suffix", true, 2),
            (" \r suffix", true, 2),
            (" \u{2029} suffix", true, 4),
        ] {
            let spans = [UiTextSpan::plain(source)];
            let mut cursor = SourceSpanCursor::new(&spans, preserve_whitespace);
            cursor.skip_normalized_whitespace("suffix");

            assert_eq!(0, cursor.index);
            assert_eq!(expected_offset, cursor.offset);
        }
    }
}

#[path = "ui_tree_canvas_hit_text_link_methods/hit_link.rs"]
mod hit_link;
use hit_link::{push_link_hit, whitespace_prefix_has_line_break};
