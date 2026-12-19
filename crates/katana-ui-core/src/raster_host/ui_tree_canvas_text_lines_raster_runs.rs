use super::bidi_context::{bidi_context_for_fragment, fragment_has_strong_direction};

use super::{
    SpanTextRenderers, UiTextSpan, UiTreeTextMetrics, span_visible_part_bounds_with_edges,
};

use crate::raster_host::text::{RichTextBidiContext, RichTextLineSpan};

use crate::raster_host::ui_tree_canvas_text_line_width::span_rich_text_style;

use std::ops::Range;

use unicode_bidi::{BidiInfo, Level};

struct VisualPositionState {
    positioned: Vec<PositionedSpan>,
    cursor: isize,
    reorders_spans: bool,
    shaping_run_index: usize,
}

pub(in crate::raster_host) struct PositionedSpan {
    pub(in crate::raster_host) line_span_index: usize,
    pub(in crate::raster_host) shaping_run_index: usize,
    pub(in crate::raster_host) shaping_run_x: isize,
    pub(in crate::raster_host) span: UiTextSpan,
    pub(in crate::raster_host) x: isize,
    pub(in crate::raster_host) width: usize,
    source_range: Range<usize>,
    source_span_range: Range<usize>,
    pub(super) bidi_context: Option<RichTextBidiContext>,
    pub(in crate::raster_host) resolved_rtl: bool,
}

fn fragments_for_range(
    line: &[UiTextSpan],
    visual_range: &Range<usize>,
    level: Level,
    x: isize,
) -> Vec<PositionedSpan> {
    let mut fragments = Vec::new();
    let mut source_start = 0;
    for (line_span_index, source_span) in line.iter().enumerate() {
        let source_end = source_start + source_span.text.len();
        let source_span_range = source_start..source_end;
        if let Some(fragment_range) = intersection(&source_span_range, visual_range) {
            let local = (fragment_range.start - source_start)..(fragment_range.end - source_start);
            let mut span = source_span.clone();
            span.text = source_span.text[local].to_owned();
            fragments.push(PositionedSpan {
                line_span_index,
                shaping_run_index: 0,
                shaping_run_x: x,
                span,
                x,
                width: 0,
                bidi_context: None,
                resolved_rtl: level.is_rtl(),
                source_range: fragment_range,
                source_span_range,
            });
        }
        source_start = source_end;
    }
    fragments.sort_by_key(|fragment| fragment.source_range.start);
    fragments
}

fn position_shaping_group(
    text: &str,
    metrics: UiTreeTextMetrics,
    renderers: SpanTextRenderers<'_>,
    levels: &[Level],
    visual_range: &Range<usize>,
    level: Level,
    mut group: Vec<PositionedSpan>,
    state: &mut VisualPositionState,
) {
    let shaping_run_x = state.cursor;
    let renderer = renderers.for_span(&group[0].span);
    let group_range = group[0].source_range.start..group[group.len() - 1].source_range.end;
    let context_range = if group
        .iter()
        .any(|fragment| fragment_has_strong_direction(&fragment.span.text))
    {
        visual_range.clone()
    } else {
        group_range
    };
    let bidi_context = bidi_context_for_fragment(text, levels, &context_range);
    let rich_spans = group
        .iter()
        .map(|fragment| {
            renderer.rich_line_span(
                fragment.span.text.clone(),
                span_rich_text_style(&fragment.span, metrics, 0),
            )
        })
        .collect::<Vec<RichTextLineSpan>>();
    let (layout, group_width) = renderer.measure_rich_span_layout_with_bidi_context(
        &rich_spans,
        bidi_context.as_ref(),
        level.is_rtl(),
    );
    for (fragment, (offset, width)) in group.iter_mut().zip(layout) {
        fragment.x = state.cursor.saturating_add(offset as isize);
        fragment.width = width;
        fragment.shaping_run_x = shaping_run_x;
        fragment.bidi_context = bidi_context.clone();
        fragment.shaping_run_index = state.shaping_run_index;
        fragment.resolved_rtl = level.is_rtl();
    }
    state.cursor = state.cursor.saturating_add(group_width as isize);
    state.positioned.extend(group);
    state.shaping_run_index = state.shaping_run_index.saturating_add(1);
}

fn intersection(left: &Range<usize>, right: &Range<usize>) -> Option<Range<usize>> {
    let start = left.start.max(right.start);
    let end = left.end.min(right.end);
    (start < end).then_some(start..end)
}

#[cfg(test)]
fn fragment_slice_range(
    text: &str,
    source_text: &str,
    fragment_range: &Range<usize>,
    source_start: usize,
) -> Option<Range<usize>> {
    let start = fragment_range.start.checked_sub(source_start)?;
    let end = fragment_range.end.checked_sub(source_start)?;
    (text.is_char_boundary(fragment_range.start)
        && text.is_char_boundary(fragment_range.end)
        && source_text.is_char_boundary(start)
        && source_text.is_char_boundary(end))
    .then_some(start..end)
}

#[cfg(test)]
#[path = "ui_tree_canvas_text_lines_raster_runs/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_text_lines_raster_runs/visual_span_position.rs"]
mod visual_span_position;
pub(super) use visual_span_position::is_code;
#[cfg(test)]
use visual_span_position::split_shaping_groups;
pub(in crate::raster_host) use visual_span_position::visual_span_positions;
