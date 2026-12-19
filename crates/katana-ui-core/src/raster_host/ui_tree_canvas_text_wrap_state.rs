use super::super::super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

use crate::raster_host::ui_tree_canvas_text_line_width::{SpanTextRenderers, span_part_width};

use katana_ui_core::render_model::UiTextSpan;

#[path = "ui_tree_canvas_text_wrap_segments.rs"]
mod segments;

use segments::{segment_with_text, span_segments_with_source_metadata};

#[path = "ui_tree_canvas_text_wrap_state_separator.rs"]
mod separator;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct WrappedTextLine<T> {
    pub(super) content: T,
    pub(super) separator_before: String,
    pub(super) separator_is_explicit: bool,
}

pub(super) struct SpanWrapState {
    max_width: usize,
    preserve_whitespace: bool,
    lines: Vec<WrappedTextLine<Vec<UiTextSpan>>>,
    current_line: Vec<UiTextSpan>,
    current_separator_before: String,
    current_separator_is_explicit: bool,
    current_separator_is_automatic_wrap: bool,
    current_width: usize,
}

#[cfg(test)]
#[path = "ui_tree_canvas_text_wrap_state/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_text_wrap_state/finish_line_start.rs"]
mod finish_line_start;
use finish_line_start::leading_whitespace;

#[path = "ui_tree_canvas_text_wrap_state/push_segment.rs"]
mod push_segment;
#[cfg(test)]
pub(super) use push_segment::span_segments;
