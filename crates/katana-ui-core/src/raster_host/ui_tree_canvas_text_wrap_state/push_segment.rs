#[cfg(test)]
use super::segments;
use super::{
    SpanTextRenderers, SpanWrapState, UiTextSpan, UiTreeTextMetrics, WrappedTextLine,
    leading_whitespace, segment_with_text, span_part_width, span_segments_with_source_metadata,
};

#[cfg(test)]
pub(in super::super) fn span_segments(span: &UiTextSpan) -> Vec<UiTextSpan> {
    segments::span_segments(span)
}

impl SpanWrapState {
    #[cfg(test)]
    pub(in super::super) fn push(
        &mut self,
        renderers: SpanTextRenderers<'_>,
        segment: UiTextSpan,
        metrics: UiTreeTextMetrics,
    ) {
        self.push_with_source_adjacency(renderers, segment, metrics, true, "");
    }

    pub(in super::super) fn push_spans(
        &mut self,
        renderers: SpanTextRenderers<'_>,
        spans: &[UiTextSpan],
        metrics: UiTreeTextMetrics,
    ) {
        let mut previous_source_span_ends_with_carriage_return = false;
        for span in spans {
            for segment in span_segments_with_source_metadata(span) {
                let source_adjacent_to_carriage_return = segment.lf_follows_carriage_return
                    || (segment.lf_is_at_source_span_start
                        && previous_source_span_ends_with_carriage_return);
                self.push_with_source_adjacency(
                    renderers,
                    segment.span,
                    metrics,
                    source_adjacent_to_carriage_return,
                    segment.whitespace_before_separator.as_str(),
                );
            }
            if !span.text.is_empty() {
                previous_source_span_ends_with_carriage_return = span.text.ends_with('\r');
            }
        }
    }

    pub(super) fn push_with_source_adjacency(
        &mut self,
        renderers: SpanTextRenderers<'_>,
        segment: UiTextSpan,
        metrics: UiTreeTextMetrics,
        source_adjacent_to_carriage_return: bool,
        whitespace_before_separator: &str,
    ) {
        if matches!(
            segment.text.as_str(),
            "\n" | "\r" | "\r\n" | "\u{2028}" | "\u{2029}"
        ) {
            self.push_separator(
                segment.text.as_str(),
                source_adjacent_to_carriage_return,
                whitespace_before_separator,
            );
            return;
        }
        self.push_content_segment(renderers, segment, metrics);
    }

    pub(super) fn push_content_segment(
        &mut self,
        renderers: SpanTextRenderers<'_>,
        mut segment: UiTextSpan,
        metrics: UiTreeTextMetrics,
    ) {
        let preserve_segment_whitespace =
            self.preserve_whitespace || segment.style.inline_code || segment.style.monospace;
        if !preserve_segment_whitespace && self.current_width == 0 {
            if self.current_separator_is_automatic_wrap {
                /* WHY: チャンク境界の自動改行へ、コピー時に使う元の区切り空白を蓄積する。 */
                let source_whitespace = leading_whitespace(segment.text.as_str());
                if self.current_separator_before == "\n" {
                    self.current_separator_before = source_whitespace.to_owned();
                } else {
                    self.current_separator_before.push_str(source_whitespace);
                }
            }
            segment.text = segment.text.trim_start().to_string();
        }
        if segment.text.is_empty() {
            return;
        }
        let width = span_part_width(renderers, &segment, metrics, preserve_segment_whitespace);
        if self.current_width > 0 && self.current_width.saturating_add(width) > self.max_width {
            let source_separator = if preserve_segment_whitespace {
                ""
            } else {
                leading_whitespace(segment.text.as_str())
            };
            self.start_new_line(source_separator, false);
        }
        if !preserve_segment_whitespace && self.current_width == 0 {
            segment.text = segment.text.trim_start().to_string();
        }
        if !preserve_segment_whitespace && segment.text.trim().is_empty() && self.current_width == 0
        {
            return;
        }
        let width = span_part_width(renderers, &segment, metrics, preserve_segment_whitespace);
        if width > self.max_width {
            self.push_oversized_segment(renderers, segment, metrics);
            return;
        }
        self.current_width = self.current_width.saturating_add(width);
        self.current_line.push(segment);
    }

    pub(super) fn push_current_line(&mut self) {
        self.lines.push(WrappedTextLine {
            content: std::mem::take(&mut self.current_line),
            separator_before: std::mem::take(&mut self.current_separator_before),
            separator_is_explicit: std::mem::replace(
                &mut self.current_separator_is_explicit,
                false,
            ),
        });
        self.current_separator_is_automatic_wrap = false;
        self.current_width = 0;
    }

    pub(super) fn push_oversized_segment(
        &mut self,
        renderers: SpanTextRenderers<'_>,
        segment: UiTextSpan,
        metrics: UiTreeTextMetrics,
    ) {
        debug_assert_eq!(
            0, self.current_width,
            "oversized segments must start on a fresh line"
        );
        let preserve_segment_whitespace =
            self.preserve_whitespace || segment.style.inline_code || segment.style.monospace;
        let mut chunk = String::new();
        for character in segment.text.chars() {
            let mut candidate = chunk.clone();
            candidate.push(character);
            let candidate_segment = segment_with_text(&segment, candidate.as_str());
            let candidate_width = span_part_width(
                renderers,
                &candidate_segment,
                metrics,
                preserve_segment_whitespace,
            );
            if candidate_width > self.max_width && !chunk.is_empty() {
                self.push_current_chunk(&segment, &mut chunk, renderers, metrics);
            }
            chunk.push(character);
        }
        self.push_current_chunk(&segment, &mut chunk, renderers, metrics);
    }
}
