use super::{
    SpanTextRenderers, SpanWrapState, UiTextSpan, UiTreeTextMetrics, WrappedTextLine,
    segment_with_text, span_part_width,
};

impl SpanWrapState {
    pub(in super::super) fn new(max_width: usize, preserve_whitespace: bool) -> Self {
        Self {
            max_width,
            preserve_whitespace,
            lines: Vec::new(),
            current_line: Vec::new(),
            current_separator_before: String::new(),
            current_separator_is_explicit: false,
            current_separator_is_automatic_wrap: false,
            current_width: 0,
        }
    }

    #[cfg(test)]
    pub(in super::super) fn finish(self) -> Vec<Vec<UiTextSpan>> {
        self.finish_with_metadata()
            .into_iter()
            .map(|line| line.content)
            .collect()
    }

    pub(in super::super) fn finish_with_metadata(
        mut self,
    ) -> Vec<WrappedTextLine<Vec<UiTextSpan>>> {
        if !self.current_line.is_empty()
            || self.lines.is_empty()
            || self.current_separator_is_explicit
        {
            self.push_current_line();
        }
        self.lines
    }

    pub(super) fn start_new_line(
        &mut self,
        next_separator_before: &str,
        separator_is_explicit: bool,
    ) {
        self.start_new_line_with_source_adjacency(
            next_separator_before,
            separator_is_explicit,
            true,
        );
    }

    pub(super) fn start_new_line_with_source_adjacency(
        &mut self,
        next_separator_before: &str,
        separator_is_explicit: bool,
        source_adjacent_to_carriage_return: bool,
    ) {
        if source_adjacent_to_carriage_return
            && self.current_line.is_empty()
            && self.current_separator_is_explicit
            && self.current_separator_before.ends_with('\r')
            && next_separator_before == "\n"
        {
            self.current_separator_before.push('\n');
            return;
        }
        if self.current_line.is_empty() {
            if !separator_is_explicit {
                return;
            }
            if self.current_separator_is_explicit || self.lines.is_empty() {
                self.push_current_line();
            }
        } else {
            self.push_current_line();
        }
        self.current_separator_before = next_separator_before.to_owned();
        self.current_separator_is_explicit = separator_is_explicit;
        self.current_separator_is_automatic_wrap = !separator_is_explicit;
    }

    pub(super) fn push_current_chunk(
        &mut self,
        segment: &UiTextSpan,
        chunk: &mut String,
        renderers: SpanTextRenderers<'_>,
        metrics: UiTreeTextMetrics,
    ) {
        if chunk.is_empty() {
            return;
        }
        let next = segment_with_text(segment, chunk.as_str());
        let preserve_segment_whitespace =
            self.preserve_whitespace || segment.style.inline_code || segment.style.monospace;
        let width = span_part_width(renderers, &next, metrics, preserve_segment_whitespace);
        self.current_width = width;
        self.current_line.push(next);
        self.start_new_line("\n", false);
        chunk.clear();
    }
}

pub(super) fn leading_whitespace(text: &str) -> &str {
    let separator_length = text
        .char_indices()
        .find_map(|(index, character)| (!character.is_whitespace()).then_some(index))
        .unwrap_or(text.len());
    &text[..separator_length]
}
